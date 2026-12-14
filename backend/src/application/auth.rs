use super::ports::{ChallengeRepository, Mailer, Security, UserRepository};
use crate::domain::{AppError, Challenge, Result, Role, User};
use rand::Rng;
use std::sync::Arc;
use uuid::Uuid;

pub struct AuthService {
    pub users: Arc<dyn UserRepository>,
    pub challenges: Arc<dyn ChallengeRepository>,
    pub security: Arc<dyn Security>,
    pub mailer: Arc<dyn Mailer>,
    pub dummy_hash: String,
}
impl AuthService {
    pub async fn login(&self, email: String, password: String) -> Result<Challenge> {
        if email.len() > 254 || password.len() > 1024 {
            return Err(AppError::Unauthorized);
        }
        let user = self.users.by_email(&email.trim().to_lowercase()).await?;
        // Unknown accounts still perform password hashing to reduce timing disclosure.
        let hash = user
            .as_ref()
            .map(|u| u.password_hash.clone())
            .unwrap_or_else(|| self.dummy_hash.clone());
        let security = self.security.clone();
        let valid = tokio::task::spawn_blocking(move || security.verify_password(&password, &hash))
            .await
            .map_err(|_| AppError::Internal)?;
        if !valid {
            return Err(AppError::Unauthorized);
        }
        let user = user.ok_or(AppError::Unauthorized)?;
        let id = Uuid::new_v4().to_string();
        let code = format!("{:06}", rand::thread_rng().gen_range(0..1_000_000));
        let challenge = Challenge {
            code_digest: self.security.code_digest(&id, &code),
            id,
            user_id: user.id,
            expires_at: chrono::Utc::now().timestamp() + 300,
        };
        self.challenges.create(&challenge).await?;
        if let Err(error) = self
            .mailer
            .send_code(&user.email, &challenge.id, &code)
            .await
        {
            self.challenges.revoke(&challenge.id).await?;
            return Err(error);
        }
        tracing::info!(event = "login_challenge_issued");
        Ok(challenge)
    }
    pub async fn verify(&self, id: &str, code: &str) -> Result<(String, User)> {
        if Uuid::parse_str(id).is_err()
            || code.len() != 6
            || !code.bytes().all(|c| c.is_ascii_digit())
        {
            return Err(AppError::Unauthorized);
        }
        let now = chrono::Utc::now().timestamp();
        let digest = self.security.code_digest(id, code);
        let user_id = self.challenges.consume(id, &digest, now).await?;
        let user = self
            .users
            .by_id(&user_id)
            .await?
            .ok_or(AppError::Unauthorized)?;
        let token = self.security.issue_token(&user.id, now)?;
        tracing::info!(event = "login_verified", user_id = %user.id);
        Ok((token, user))
    }
    pub async fn skip_for_development(&self, id: &str) -> Result<(String, User)> {
        if Uuid::parse_str(id).is_err() {
            return Err(AppError::Unauthorized);
        }
        let now = chrono::Utc::now().timestamp();
        let user_id = self.challenges.consume_for_development(id, now).await?;
        let user = self
            .users
            .by_id(&user_id)
            .await?
            .ok_or(AppError::Unauthorized)?;
        let token = self.security.issue_token(&user.id, now)?;
        tracing::info!(event = "development_2fa_skipped", user_id = %user.id);
        Ok((token, user))
    }
    pub async fn authenticate(&self, token: &str) -> Result<User> {
        let id = self.security.verify_token(token)?;
        self.users.by_id(&id).await?.ok_or(AppError::Unauthorized)
    }
    pub async fn seed(&self, admin_password: &str, staff_password: &str) -> Result<Vec<User>> {
        let security = self.security.clone();
        let passwords = [admin_password.to_owned(), staff_password.to_owned()];
        let hashes = tokio::task::spawn_blocking(move || {
            passwords
                .iter()
                .map(|p| security.hash_password(p))
                .collect::<Result<Vec<_>>>()
        })
        .await
        .map_err(|_| AppError::Internal)??;
        let users = vec![
            User {
                id: Uuid::new_v4().to_string(),
                name: "Admin".into(),
                email: "admin@example.com".into(),
                password_hash: hashes[0].clone(),
                role: Role::Admin,
                created_at: chrono::Utc::now().timestamp(),
                updated_at: chrono::Utc::now().timestamp(),
            },
            User {
                id: Uuid::new_v4().to_string(),
                name: "James Bond".into(),
                email: "jamesbond@example.com".into(),
                password_hash: hashes[1].clone(),
                role: Role::Staff,
                created_at: chrono::Utc::now().timestamp(),
                updated_at: chrono::Utc::now().timestamp(),
            },
        ];
        self.users.seed(&users).await?;
        let mut result = Vec::new();
        for user in users {
            result.push(
                self.users
                    .by_email(&user.email)
                    .await?
                    .ok_or(AppError::Internal)?,
            );
        }
        Ok(result)
    }
}
