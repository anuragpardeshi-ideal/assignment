use super::AppState;
use crate::domain::{AppError, User};
use axum::{
    Json,
    extract::{ConnectInfo, FromRequest, FromRequestParts, Request, State},
    http::request::Parts,
    middleware::Next,
    response::{IntoResponse, Response},
};
use serde::de::DeserializeOwned;
use std::{
    net::SocketAddr,
    sync::{Arc, Mutex},
};

pub struct AuthUser(pub User);
impl FromRequestParts<Arc<AppState>> for AuthUser {
    type Rejection = AppError;
    async fn from_request_parts(
        parts: &mut Parts,
        state: &Arc<AppState>,
    ) -> Result<Self, Self::Rejection> {
        let token = parts
            .headers
            .get("authorization")
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.strip_prefix("Bearer "))
            .ok_or(AppError::Unauthorized)?;
        state.auth.authenticate(token).await.map(Self)
    }
}
pub struct ApiJson<T>(pub T);
impl<S, T> FromRequest<S> for ApiJson<T>
where
    S: Send + Sync,
    T: DeserializeOwned,
{
    type Rejection = AppError;
    async fn from_request(req: Request, state: &S) -> Result<Self, Self::Rejection> {
        Json::<T>::from_request(req, state)
            .await
            .map(|Json(value)| Self(value))
            .map_err(|_| AppError::Validation("Invalid JSON body or request fields.".into()))
    }
}
pub async fn rate_limit(
    State(state): State<Arc<AppState>>,
    request: Request,
    next: Next,
) -> Response {
    let path = request.uri().path();
    let sensitive =
        path.starts_with("/auth/") || path == "/seed/users" || path.starts_with("/dev/");
    if sensitive {
        // Ignore forwarded headers: only a configured trusted proxy may supply client IPs.
        let ip = request
            .extensions()
            .get::<ConnectInfo<SocketAddr>>()
            .map(|info| info.0.ip().to_string())
            .unwrap_or_else(|| "local-test".into());
        let bucket = state
            .rate_limits
            .get_with(format!("{ip}:{path}"), || Arc::new(Mutex::new(0)));
        let allowed = {
            let mut count = bucket.lock().expect("rate counter lock");
            *count += 1;
            *count <= if path == "/seed/users" { 5 } else { 20 }
        };
        if !allowed {
            return AppError::RateLimited.into_response();
        }
    }
    next.run(request).await
}
