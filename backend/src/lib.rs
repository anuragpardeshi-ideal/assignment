pub mod application;
pub mod config;
pub mod domain;
pub mod http;
pub mod infrastructure;
use application::{
    auth::AuthService,
    ports::{Mailer, Security},
    tasks::TaskService,
};
use config::Config;
use domain::{AppError, Result};
use infrastructure::{
    cache::MemoryTaskCache,
    email::{DevMailer, SmtpMailer},
    security::Crypto,
    sqlite::SqliteStore,
};
use std::{sync::Arc, time::Duration};

pub async fn build_state(config: Config, store: SqliteStore) -> Result<Arc<http::AppState>> {
    config.validate()?;
    config
        .origin
        .parse::<axum::http::HeaderValue>()
        .map_err(|_| AppError::Validation("Invalid FRONTEND_ORIGIN.".into()))?;
    let security = Arc::new(Crypto::new(
        config.jwt_secret.clone(),
        config.otp_secret.clone(),
    ));
    let crypto = security.clone();
    let dummy_hash = tokio::task::spawn_blocking(move || {
        crypto.hash_password("unusable-dummy-account-password")
    })
    .await
    .map_err(|_| AppError::Internal)??;
    let dev_mailer = config.development.then(|| Arc::new(DevMailer::default()));
    let mailer: Arc<dyn Mailer> = if let Some(dev) = &dev_mailer {
        dev.clone()
    } else {
        let env = |key: &str| {
            std::env::var(key)
                .map_err(|_| AppError::Validation(format!("Missing {key} for production SMTP.")))
        };
        Arc::new(SmtpMailer::new(
            &env("SMTP_HOST")?,
            env("SMTP_USERNAME")?,
            env("SMTP_PASSWORD")?,
            env("SMTP_FROM")?,
        )?)
    };
    let store = Arc::new(store);
    Ok(Arc::new(http::AppState {
        auth: AuthService {
            users: store.clone(),
            challenges: store.clone(),
            security,
            mailer,
            dummy_hash,
        },
        tasks: TaskService {
            tasks: store.clone(),
            users: store,
            cache: Arc::new(MemoryTaskCache::new(Duration::from_secs(60))),
            gate: tokio::sync::Mutex::new(()),
        },
        config,
        dev_mailer,
        rate_limits: moka::sync::Cache::builder()
            .max_capacity(10_000)
            .time_to_live(Duration::from_secs(60))
            .build(),
    }))
}
