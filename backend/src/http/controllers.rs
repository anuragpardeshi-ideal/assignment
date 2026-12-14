use super::{
    AppState,
    dto::*,
    middleware::{ApiJson, AuthUser},
};
use crate::domain::{AppError, Result};
use axum::{
    Json,
    extract::{Query, State},
    http::StatusCode,
};
use serde_json::{Value, json};
use std::sync::Arc;

pub async fn health() -> Json<Value> {
    Json(json!({"status": "ok"}))
}
pub async fn seed(State(s): State<Arc<AppState>>) -> Result<Json<Value>> {
    let users = s
        .auth
        .seed(&s.config.admin_password, &s.config.staff_password)
        .await?;
    Ok(Json(
        json!({"users": users.into_iter().map(UserResponse::from).collect::<Vec<_>>()}),
    ))
}
pub async fn login(
    State(s): State<Arc<AppState>>,
    ApiJson(body): ApiJson<LoginRequest>,
) -> Result<Json<LoginResponse>> {
    let challenge = s.auth.login(body.email, body.password).await?;
    Ok(Json(LoginResponse {
        login_challenge_id: challenge.id,
        expires_in: 300,
    }))
}
pub async fn verify(
    State(s): State<Arc<AppState>>,
    ApiJson(body): ApiJson<VerifyRequest>,
) -> Result<Json<TokenResponse>> {
    let (token, user) = s.auth.verify(&body.login_challenge_id, &body.code).await?;
    Ok(Json(TokenResponse {
        access_token: token,
        token_type: "Bearer",
        expires_in: 900,
        user: user.into(),
    }))
}
pub async fn skip_verification(
    State(s): State<Arc<AppState>>,
    ApiJson(body): ApiJson<SkipVerificationRequest>,
) -> Result<Json<TokenResponse>> {
    if !s.config.development {
        return Err(AppError::NotFound);
    }
    let (token, user) = s
        .auth
        .skip_for_development(&body.login_challenge_id)
        .await?;
    Ok(Json(TokenResponse {
        access_token: token,
        token_type: "Bearer",
        expires_in: 900,
        user: user.into(),
    }))
}
pub async fn email(
    State(s): State<Arc<AppState>>,
    query: std::result::Result<Query<EmailQuery>, axum::extract::rejection::QueryRejection>,
) -> Result<Json<crate::infrastructure::email::DevEmail>> {
    let Query(query) =
        query.map_err(|_| AppError::Validation("Provide login_challenge_id.".into()))?;
    s.dev_mailer
        .as_ref()
        .and_then(|mail| mail.latest(&query.login_challenge_id))
        .map(Json)
        .ok_or(AppError::NotFound)
}
pub async fn create_task(
    State(s): State<Arc<AppState>>,
    AuthUser(user): AuthUser,
    ApiJson(body): ApiJson<CreateTaskRequest>,
) -> Result<(StatusCode, Json<TaskResponse>)> {
    let task = s
        .tasks
        .create(&user, body.title, body.description, body.priority.into())
        .await?;
    Ok((StatusCode::CREATED, Json(task.into())))
}
pub async fn all_tasks(
    State(s): State<Arc<AppState>>,
    AuthUser(user): AuthUser,
) -> Result<Json<Value>> {
    Ok(Json(
        json!({"tasks": s.tasks.all(&user).await?.into_iter().map(TaskResponse::from).collect::<Vec<_>>() }),
    ))
}
pub async fn staff(
    State(s): State<Arc<AppState>>,
    AuthUser(user): AuthUser,
) -> Result<Json<Value>> {
    Ok(Json(
        json!({"users": s.tasks.staff(&user).await?.into_iter().map(UserResponse::from).collect::<Vec<_>>() }),
    ))
}
pub async fn assign(
    State(s): State<Arc<AppState>>,
    AuthUser(user): AuthUser,
    ApiJson(body): ApiJson<AssignRequest>,
) -> Result<Json<Value>> {
    s.tasks
        .assign(&user, body.task_ids, &body.assignee_id)
        .await?;
    Ok(Json(json!({"message": "Tasks assigned successfully."})))
}
pub async fn my_tasks(
    State(s): State<Arc<AppState>>,
    AuthUser(user): AuthUser,
) -> Result<Json<MyTasksResponse>> {
    let (tasks, hit) = s.tasks.mine(&user).await?;
    let total = tasks.len();
    Ok(Json(MyTasksResponse {
        tasks: tasks
            .into_iter()
            .map(|task| TaskResponse {
                assigned_to: Some(user.email.clone()),
                ..TaskResponse::from(task)
            })
            .collect(),
        user: MyTasksUser {
            email: user.email,
            role: user.role,
        },
        summary: MyTasksSummary {
            total_assigned_tasks: total,
        },
        total,
        cache: CacheMetadata { hit },
    }))
}
