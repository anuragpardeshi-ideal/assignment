mod controllers;
pub mod dto;
mod error;
mod middleware;
use crate::{
    application::{auth::AuthService, tasks::TaskService},
    config::Config,
    infrastructure::email::DevMailer,
};
use axum::{
    Router,
    extract::DefaultBodyLimit,
    http::{HeaderValue, Method, header},
    routing::{get, post},
};
use moka::sync::Cache;
use std::{
    sync::{Arc, Mutex},
    time::Duration,
};
use tower_http::{
    cors::CorsLayer, set_header::SetResponseHeaderLayer, timeout::TimeoutLayer, trace::TraceLayer,
};

pub struct AppState {
    pub auth: AuthService,
    pub tasks: TaskService,
    pub config: Config,
    pub dev_mailer: Option<Arc<DevMailer>>,
    pub rate_limits: Cache<String, Arc<Mutex<u32>>>,
}
pub fn router(state: Arc<AppState>) -> Router {
    let mut routes = Router::new()
        .route("/health", get(controllers::health))
        .route("/auth/login", post(controllers::login))
        .route("/auth/verify-2fa", post(controllers::verify))
        .route(
            "/tasks",
            get(controllers::all_tasks).post(controllers::create_task),
        )
        .route("/tasks/assign", post(controllers::assign))
        .route("/tasks/view-my-tasks", get(controllers::my_tasks))
        .route("/users", get(controllers::staff));
    if state.config.development {
        routes = routes
            .route("/seed/users", post(controllers::seed))
            .route("/dev/email-logs/latest", get(controllers::email))
            .route("/dev/auth/skip-2fa", post(controllers::skip_verification));
    }
    let origin: HeaderValue = state
        .config
        .origin
        .parse()
        .expect("origin validated at startup");
    routes
        .fallback(|| async { crate::domain::AppError::NotFound })
        .layer(axum::middleware::from_fn_with_state(
            state.clone(),
            middleware::rate_limit,
        ))
        .layer(DefaultBodyLimit::max(16 * 1024))
        .layer(
            CorsLayer::new()
                .allow_origin(origin)
                .allow_methods([Method::GET, Method::POST])
                .allow_headers([header::AUTHORIZATION, header::CONTENT_TYPE]),
        )
        .layer(SetResponseHeaderLayer::overriding(
            header::CACHE_CONTROL,
            HeaderValue::from_static("no-store"),
        ))
        .layer(SetResponseHeaderLayer::overriding(
            header::X_CONTENT_TYPE_OPTIONS,
            HeaderValue::from_static("nosniff"),
        ))
        .layer(TimeoutLayer::with_status_code(
            axum::http::StatusCode::REQUEST_TIMEOUT,
            Duration::from_secs(30),
        ))
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}
