use crate::{
    application::ports::Mailer,
    domain::{AppError, Result},
};
use async_trait::async_trait;
use lettre::{
    AsyncSmtpTransport, AsyncTransport, Message, Tokio1Executor,
    transport::smtp::authentication::Credentials,
};
use moka::sync::Cache;
use serde::Serialize;
use std::time::Duration;

#[derive(Clone, Serialize)]
pub struct DevEmail {
    pub login_challenge_id: String,
    pub to: String,
    pub code: String,
}
pub struct DevMailer {
    outbox: Cache<String, DevEmail>,
}
impl Default for DevMailer {
    fn default() -> Self {
        Self {
            outbox: Cache::builder()
                .max_capacity(100)
                .time_to_live(Duration::from_secs(300))
                .build(),
        }
    }
}
impl DevMailer {
    pub fn latest(&self, id: &str) -> Option<DevEmail> {
        self.outbox.get(id)
    }
}
#[async_trait]
impl Mailer for DevMailer {
    async fn send_code(&self, email: &str, challenge_id: &str, code: &str) -> Result<()> {
        self.outbox.insert(
            challenge_id.into(),
            DevEmail {
                login_challenge_id: challenge_id.into(),
                to: email.into(),
                code: code.into(),
            },
        );
        Ok(())
    }
}
pub struct SmtpMailer {
    transport: AsyncSmtpTransport<Tokio1Executor>,
    from: String,
}
impl SmtpMailer {
    pub fn new(host: &str, username: String, password: String, from: String) -> Result<Self> {
        let transport = AsyncSmtpTransport::<Tokio1Executor>::relay(host)
            .map_err(|_| AppError::Validation("Invalid SMTP host.".into()))?
            .credentials(Credentials::new(username, password))
            .timeout(Some(Duration::from_secs(10)))
            .build();
        Ok(Self { transport, from })
    }
}
#[async_trait]
impl Mailer for SmtpMailer {
    async fn send_code(&self, email: &str, _challenge_id: &str, code: &str) -> Result<()> {
        let message = Message::builder()
            .from(self.from.parse().map_err(|_| AppError::Internal)?)
            .to(email.parse().map_err(|_| AppError::Internal)?)
            .subject("Your Taskflow verification code")
            .body(format!(
                "Your verification code is {code}. It expires in 5 minutes."
            ))
            .map_err(|_| AppError::Internal)?;
        self.transport
            .send(message)
            .await
            .map_err(|_| AppError::Unavailable)?;
        Ok(())
    }
}
