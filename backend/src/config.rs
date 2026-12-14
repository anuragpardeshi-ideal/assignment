use crate::domain::{AppError, Result};
#[derive(Clone)]
pub struct Config {
    pub database_url: String,
    pub jwt_secret: String,
    pub otp_secret: String,
    pub development: bool,
    pub bind: String,
    pub origin: String,
    pub admin_password: String,
    pub staff_password: String,
}
impl Config {
    pub fn from_env() -> Result<Self> {
        let required = |key: &str| {
            std::env::var(key)
                .map_err(|_| AppError::Validation(format!("Missing {key}. Run make setup.")))
        };
        let development =
            std::env::var("APP_ENV").unwrap_or_else(|_| "production".into()) == "development";
        let config = Self {
            database_url: required("DATABASE_URL")?,
            jwt_secret: required("JWT_SECRET")?,
            otp_secret: required("OTP_SECRET")?,
            development,
            bind: std::env::var("BIND_ADDRESS").unwrap_or_else(|_| "127.0.0.1:8080".into()),
            origin: std::env::var("FRONTEND_ORIGIN")
                .unwrap_or_else(|_| "http://localhost:5173".into()),
            admin_password: std::env::var("SEED_ADMIN_PASSWORD").unwrap_or_default(),
            staff_password: std::env::var("SEED_STAFF_PASSWORD").unwrap_or_default(),
        };
        config.validate()?;
        Ok(config)
    }
    pub fn validate(&self) -> Result<()> {
        if self.jwt_secret.len() < 32
            || self.otp_secret.len() < 32
            || self.jwt_secret == self.otp_secret
        {
            return Err(AppError::Validation(
                "Provide distinct JWT_SECRET and OTP_SECRET values of at least 32 bytes.".into(),
            ));
        }
        if self.development && (self.admin_password.len() < 12 || self.staff_password.len() < 12) {
            return Err(AppError::Validation(
                "Development seed passwords must contain at least 12 characters.".into(),
            ));
        }
        if !self.development && (!self.admin_password.is_empty() || !self.staff_password.is_empty())
        {
            return Err(AppError::Validation(
                "Remove development seed passwords in production.".into(),
            ));
        }
        Ok(())
    }
}
