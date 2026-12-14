use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode},
};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use std::sync::Arc;
use taskflow_api::{
    application::ports::{Security, UserRepository},
    build_state,
    config::Config,
    http::{AppState, router},
    infrastructure::{security::Crypto, sqlite::SqliteStore},
};
use tempfile::TempDir;
use tower::ServiceExt;

struct TestApp {
    app: Router,
    state: Arc<AppState>,
    store: SqliteStore,
    _dir: TempDir,
}
impl TestApp {
    async fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let store = SqliteStore::connect(&format!(
            "sqlite://{}",
            dir.path().join("test.db").display()
        ))
        .await
        .unwrap();
        store.migrate().await.unwrap();
        let config = Config {
            database_url: String::new(),
            jwt_secret: "j".repeat(64),
            otp_secret: "o".repeat(64),
            development: true,
            bind: "127.0.0.1:0".into(),
            origin: "http://localhost:5173".into(),
            admin_password: "AdminDemo!2026".into(),
            staff_password: "BondDemo!2026".into(),
        };
        let state = build_state(config, store.clone()).await.unwrap();
        let app = router(state.clone());
        let result = Self {
            app,
            state,
            store,
            _dir: dir,
        };
        assert_eq!(
            result
                .call("POST", "/seed/users", None, Some(json!({})))
                .await
                .0,
            200
        );
        result
    }
    async fn call(
        &self,
        method: &str,
        path: &str,
        token: Option<&str>,
        body: Option<Value>,
    ) -> (StatusCode, Value) {
        call(self.app.clone(), method, path, token, body).await
    }
    async fn challenge(&self, staff: bool) -> (String, String) {
        let (email, password) = if staff {
            ("jamesbond@example.com", "BondDemo!2026")
        } else {
            ("admin@example.com", "AdminDemo!2026")
        };
        let (status, value) = self
            .call(
                "POST",
                "/auth/login",
                None,
                Some(json!({"email": email, "password": password})),
            )
            .await;
        assert_eq!(status, 200, "{value}");
        assert!(value.get("access_token").is_none());
        let id = value["login_challenge_id"].as_str().unwrap().to_owned();
        let (status, mail) = self
            .call(
                "GET",
                &format!("/dev/email-logs/latest?login_challenge_id={id}"),
                None,
                None,
            )
            .await;
        assert_eq!(status, 200);
        (id, mail["code"].as_str().unwrap().into())
    }
    async fn login(&self, staff: bool) -> (String, String) {
        let (id, code) = self.challenge(staff).await;
        let (status, value) = self
            .call(
                "POST",
                "/auth/verify-2fa",
                None,
                Some(json!({"login_challenge_id": id, "code": code})),
            )
            .await;
        assert_eq!(status, 200, "{value}");
        (
            value["access_token"].as_str().unwrap().into(),
            value["user"]["id"].as_str().unwrap().into(),
        )
    }
    async fn task(&self, token: &str, title: &str) -> String {
        let (status, value) = self
            .call("POST", "/tasks", Some(token), Some(json!({"title": title})))
            .await;
        assert_eq!(status, 201, "{value}");
        value["id"].as_str().unwrap().into()
    }
}
async fn call(
    app: Router,
    method: &str,
    path: &str,
    token: Option<&str>,
    body: Option<Value>,
) -> (StatusCode, Value) {
    let mut request = Request::builder()
        .method(method)
        .uri(path)
        .header("content-type", "application/json");
    if let Some(token) = token {
        request = request.header("authorization", format!("Bearer {token}"));
    }
    let response = app
        .oneshot(
            request
                .body(Body::from(body.map(|b| b.to_string()).unwrap_or_default()))
                .unwrap(),
        )
        .await
        .unwrap();
    let status = response.status();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    (status, serde_json::from_slice(&bytes).unwrap())
}

#[tokio::test]
async fn complete_eleven_step_assessment() {
    let app = TestApp::new().await;
    let (admin, _) = app.login(false).await;
    let james = app
        .store
        .by_email("jamesbond@example.com")
        .await
        .unwrap()
        .unwrap();
    let mut ids = vec![];
    for index in 1..=5 {
        ids.push(app.task(&admin, &format!("Assessment task {index}")).await);
    }
    assert_eq!(
        app.call(
            "POST",
            "/tasks/assign",
            Some(&admin),
            Some(json!({"task_ids": ids[..3], "assignee_id": james.id}))
        )
        .await
        .0,
        200
    );
    let (staff, _) = app.login(true).await;
    let (status, denied) = app
        .call(
            "POST",
            "/tasks",
            Some(&staff),
            Some(json!({"title": "Forbidden task"})),
        )
        .await;
    assert_eq!(status, 403);
    assert_eq!(denied["error"]["code"], "FORBIDDEN");
    let (status, first) = app
        .call("GET", "/tasks/view-my-tasks", Some(&staff), None)
        .await;
    assert_eq!(status, 200);
    assert_eq!(first["total"], 3);
    assert_eq!(first["cache"]["hit"], false);
    for task in first["tasks"].as_array().unwrap() {
        assert_eq!(task["assigned_to"], james.email);
    }
    let (_, second) = app
        .call("GET", "/tasks/view-my-tasks", Some(&staff), None)
        .await;
    assert_eq!(second["cache"]["hit"], true);
    assert_eq!(second["tasks"], first["tasks"]);
    assert_eq!(
        app.call("GET", "/tasks", Some(&admin), None).await.1["tasks"]
            .as_array()
            .unwrap()
            .len(),
        5
    );
}

#[tokio::test]
async fn verification_expires_limits_attempts_and_rejects_replay() {
    let app = TestApp::new().await;
    let (id, code) = app.challenge(false).await;
    let wrong = if code == "000000" { "000001" } else { "000000" };
    for _ in 0..5 {
        assert_eq!(
            app.call(
                "POST",
                "/auth/verify-2fa",
                None,
                Some(json!({"login_challenge_id": id, "code": wrong}))
            )
            .await
            .0,
            401
        );
    }
    assert_eq!(
        app.call(
            "POST",
            "/auth/verify-2fa",
            None,
            Some(json!({"login_challenge_id": id, "code": code}))
        )
        .await
        .0,
        401
    );
    let (id, code) = app.challenge(false).await;
    sqlx::query("UPDATE login_challenges SET expires_at = 0 WHERE id = ?")
        .bind(&id)
        .execute(&app.store.pool)
        .await
        .unwrap();
    assert_eq!(
        app.call(
            "POST",
            "/auth/verify-2fa",
            None,
            Some(json!({"login_challenge_id": id, "code": code}))
        )
        .await
        .0,
        401
    );
    let (id, code) = app.challenge(false).await;
    let request = json!({"login_challenge_id": id, "code": code});
    assert_eq!(
        app.call("POST", "/auth/verify-2fa", None, Some(request.clone()))
            .await
            .0,
        200
    );
    assert_eq!(
        app.call("POST", "/auth/verify-2fa", None, Some(request))
            .await
            .0,
        401
    );
}

#[tokio::test]
async fn concurrent_verification_issues_only_one_token() {
    let app = TestApp::new().await;
    let (id, code) = app.challenge(false).await;
    let body = json!({"login_challenge_id": id, "code": code});
    let (a, b) = tokio::join!(
        app.call("POST", "/auth/verify-2fa", None, Some(body.clone())),
        app.call("POST", "/auth/verify-2fa", None, Some(body))
    );
    let mut statuses = [a.0.as_u16(), b.0.as_u16()];
    statuses.sort();
    assert_eq!(statuses, [200, 401]);
}

#[tokio::test]
async fn new_login_invalidates_previous_challenge_and_hashes_secrets() {
    let app = TestApp::new().await;
    let (old, code) = app.challenge(false).await;
    let (new, new_code) = app.challenge(false).await;
    assert_eq!(
        app.call(
            "POST",
            "/auth/verify-2fa",
            None,
            Some(json!({"login_challenge_id": old, "code": code}))
        )
        .await
        .0,
        401
    );
    let digest: String =
        sqlx::query_scalar("SELECT code_digest FROM login_challenges WHERE id = ?")
            .bind(new)
            .fetch_one(&app.store.pool)
            .await
            .unwrap();
    assert_ne!(digest, new_code);
    let user = app
        .store
        .by_email("admin@example.com")
        .await
        .unwrap()
        .unwrap();
    assert!(user.password_hash.starts_with("$argon2id$"));
}

#[tokio::test]
async fn permissions_and_invalid_tokens_are_enforced_on_server() {
    let app = TestApp::new().await;
    let (staff, _) = app.login(true).await;
    for path in ["/tasks", "/users"] {
        assert_eq!(app.call("GET", path, Some(&staff), None).await.0, 403);
    }
    assert_eq!(
        app.call(
            "POST",
            "/tasks/assign",
            Some(&staff),
            Some(json!({"task_ids": [], "assignee_id": "anything"}))
        )
        .await
        .0,
        403
    );
    for token in [None, Some("garbage")] {
        assert_eq!(
            app.call("GET", "/tasks/view-my-tasks", token, None).await.0,
            401
        );
    }
    let crypto = Crypto::new("j".repeat(64), "o".repeat(64));
    let user = app
        .store
        .by_email("admin@example.com")
        .await
        .unwrap()
        .unwrap();
    let expired = crypto
        .issue_token(&user.id, chrono::Utc::now().timestamp() - 901)
        .unwrap();
    assert_eq!(app.call("GET", "/tasks", Some(&expired), None).await.0, 401);
    let forged = Crypto::new("x".repeat(64), "o".repeat(64))
        .issue_token(&user.id, chrono::Utc::now().timestamp())
        .unwrap();
    assert_eq!(app.call("GET", "/tasks", Some(&forged), None).await.0, 401);
    let (admin, id) = app.login(false).await;
    sqlx::query("UPDATE users SET role = 'staff' WHERE id = ?")
        .bind(id)
        .execute(&app.store.pool)
        .await
        .unwrap();
    assert_eq!(
        app.call(
            "POST",
            "/tasks",
            Some(&admin),
            Some(json!({"title": "Role was revoked"}))
        )
        .await
        .0,
        403
    );
}

#[tokio::test]
async fn assignment_rolls_back_and_invalidates_both_owners() {
    let app = TestApp::new().await;
    let (admin, admin_id) = app.login(false).await;
    let (staff, james_id) = app.login(true).await;
    let id = app.task(&admin, "Ownership test").await;
    let unknown = uuid::Uuid::new_v4().to_string();
    assert_eq!(
        app.call(
            "POST",
            "/tasks/assign",
            Some(&admin),
            Some(json!({"task_ids": [id, unknown], "assignee_id": james_id}))
        )
        .await
        .0,
        404
    );
    assert_eq!(
        app.call("GET", "/tasks/view-my-tasks", Some(&staff), None)
            .await
            .1["total"],
        0
    );
    for body in [
        json!({"task_ids": [id, id], "assignee_id": james_id}),
        json!({"task_ids": [id], "assignee_id": admin_id}),
    ] {
        assert_eq!(
            app.call("POST", "/tasks/assign", Some(&admin), Some(body))
                .await
                .0,
            400
        );
    }
    assert_eq!(
        app.call(
            "POST",
            "/tasks/assign",
            Some(&admin),
            Some(json!({"task_ids": [id], "assignee_id": james_id}))
        )
        .await
        .0,
        200
    );
    let (_, mine) = app
        .call("GET", "/tasks/view-my-tasks", Some(&staff), None)
        .await;
    assert_eq!(mine["total"], 1);
    assert_eq!(mine["cache"]["hit"], false);
    // Admin's cache must never contain James's tasks.
    assert_eq!(
        app.call("GET", "/tasks/view-my-tasks", Some(&admin), None)
            .await
            .1["total"],
        0
    );
    let mut other = app.store.by_id(&james_id).await.unwrap().unwrap();
    other.id = uuid::Uuid::new_v4().to_string();
    other.email = "other@example.com".into();
    app.store.seed(&[other.clone()]).await.unwrap();
    assert_eq!(app.state.tasks.mine(&other).await.unwrap().0.len(), 0);
    assert_eq!(
        app.call(
            "POST",
            "/tasks/assign",
            Some(&admin),
            Some(json!({"task_ids": [id], "assignee_id": other.id}))
        )
        .await
        .0,
        200
    );
    let (_, old_owner) = app
        .call("GET", "/tasks/view-my-tasks", Some(&staff), None)
        .await;
    assert_eq!(old_owner["total"], 0);
    assert_eq!(old_owner["cache"]["hit"], false);
    let (new_tasks, hit) = app.state.tasks.mine(&other).await.unwrap();
    assert_eq!(new_tasks.len(), 1);
    assert!(!hit);
}

#[tokio::test]
async fn validation_and_sql_injection_payloads_do_not_change_authority() {
    let app = TestApp::new().await;
    let (admin, _) = app.login(false).await;
    for body in [
        json!({"title":" "}),
        json!({"title":"a".repeat(201)}),
        json!({"title":"Valid", "assigned_to":"injected"}),
    ] {
        assert_eq!(
            app.call("POST", "/tasks", Some(&admin), Some(body)).await.0,
            400
        );
    }
    let title = "Robert'); DROP TABLE users; -- <script>alert(1)</script>";
    app.task(&admin, title).await;
    assert_eq!(
        app.call("GET", "/tasks", Some(&admin), None).await.1["tasks"][0]["title"],
        title
    );
    for email in ["unknown@example.com", "' OR 1=1 --", "admin@example.com"] {
        let (status, body) = app
            .call(
                "POST",
                "/auth/login",
                None,
                Some(json!({"email":email,"password":"wrong"})),
            )
            .await;
        assert_eq!(status, 401);
        assert_eq!(body["error"]["code"], "UNAUTHORIZED");
    }
}

#[tokio::test]
async fn development_skip_is_single_use_and_respects_expiry() {
    let app = TestApp::new().await;
    let (id, code) = app.challenge(false).await;
    let body = json!({"login_challenge_id": id});
    let (status, session) = app
        .call("POST", "/dev/auth/skip-2fa", None, Some(body.clone()))
        .await;
    assert_eq!(status, 200);
    assert_eq!(session["user"]["email"], "admin@example.com");
    assert!(session["access_token"].as_str().is_some());
    assert_eq!(
        app.call("POST", "/dev/auth/skip-2fa", None, Some(body))
            .await
            .0,
        401
    );
    assert_eq!(
        app.call(
            "POST",
            "/auth/verify-2fa",
            None,
            Some(json!({"login_challenge_id": id, "code": code}))
        )
        .await
        .0,
        401
    );
    let (expired_id, _) = app.challenge(true).await;
    sqlx::query("UPDATE login_challenges SET expires_at = 0 WHERE id = ?")
        .bind(&expired_id)
        .execute(&app.store.pool)
        .await
        .unwrap();
    assert_eq!(
        app.call(
            "POST",
            "/dev/auth/skip-2fa",
            None,
            Some(json!({"login_challenge_id": expired_id}))
        )
        .await
        .0,
        401
    );
}

#[tokio::test]
async fn development_routes_are_absent_when_disabled_and_seed_is_idempotent() {
    let mut app = TestApp::new().await;
    let before = app
        .store
        .by_email("admin@example.com")
        .await
        .unwrap()
        .unwrap()
        .id;
    app.call("POST", "/seed/users", None, Some(json!({}))).await;
    assert_eq!(
        app.store
            .by_email("admin@example.com")
            .await
            .unwrap()
            .unwrap()
            .id,
        before
    );
    app.app = Router::new();
    Arc::get_mut(&mut app.state).unwrap().config.development = false;
    let production_routes = router(app.state.clone());
    assert_eq!(
        call(
            production_routes.clone(),
            "POST",
            "/seed/users",
            None,
            Some(json!({}))
        )
        .await
        .0,
        404
    );
    assert_eq!(
        call(
            production_routes.clone(),
            "GET",
            "/dev/email-logs/latest?login_challenge_id=x",
            None,
            None
        )
        .await
        .0,
        404
    );
    assert_eq!(
        call(
            production_routes,
            "POST",
            "/dev/auth/skip-2fa",
            None,
            Some(json!({"login_challenge_id":"x"}))
        )
        .await
        .0,
        404
    );
    assert!(app.state.config.validate().is_err());
}

#[tokio::test]
async fn auth_rate_limit_and_security_headers() {
    let app = TestApp::new().await;
    for _ in 0..20 {
        assert_eq!(
            app.call(
                "POST",
                "/auth/verify-2fa",
                None,
                Some(json!({"login_challenge_id":"bad","code":"000000"}))
            )
            .await
            .0,
            401
        );
    }
    let response = app
        .app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/auth/verify-2fa")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), 429);
    assert_eq!(response.headers()["retry-after"], "60");
    assert_eq!(response.headers()["cache-control"], "no-store");
    assert_eq!(response.headers()["x-content-type-options"], "nosniff");
}

#[tokio::test]
async fn cache_expiry_causes_a_miss() {
    use std::time::Duration;
    use taskflow_api::{application::ports::TaskCache, infrastructure::cache::MemoryTaskCache};
    let cache = MemoryTaskCache::new(Duration::from_millis(500));
    cache.put("one", vec![]);
    assert!(cache.get("one").is_some());
    assert!(cache.get("two").is_none());
    tokio::time::sleep(Duration::from_millis(600)).await;
    assert!(cache.get("one").is_none());
}
