use crate::{
    application::ports::Security,
    domain::{AppError, Result},
};
use argon2::{
    Argon2, PasswordHash, PasswordHasher, PasswordVerifier,
    password_hash::{SaltString, rand_core::OsRng},
};
use hmac::{Hmac, Mac};
use jsonwebtoken::{Algorithm, DecodingKey, EncodingKey, Header, Validation, decode, encode};
use serde::{Deserialize, Serialize};
use sha2::Sha256;

pub struct Crypto {
    jwt_secret: String,
    otp_secret: String,
}
#[derive(Serialize, Deserialize)]
struct Claims {
    sub: String,
    exp: i64,
    iat: i64,
    iss: String,
    aud: String,
}
impl Crypto {
    pub fn new(jwt_secret: String, otp_secret: String) -> Self {
        Self {
            jwt_secret,
            otp_secret,
        }
    }
}
impl Security for Crypto {
    fn hash_password(&self, password: &str) -> Result<String> {
        Argon2::default()
            .hash_password(password.as_bytes(), &SaltString::generate(&mut OsRng))
            .map(|hash| hash.to_string())
            .map_err(|_| AppError::Internal)
    }
    fn verify_password(&self, password: &str, hash: &str) -> bool {
        PasswordHash::new(hash).is_ok_and(|hash| {
            Argon2::default()
                .verify_password(password.as_bytes(), &hash)
                .is_ok()
        })
    }
    fn code_digest(&self, challenge: &str, code: &str) -> String {
        let mut mac = Hmac::<Sha256>::new_from_slice(self.otp_secret.as_bytes())
            .expect("HMAC accepts any key size");
        mac.update(challenge.as_bytes());
        mac.update(b":");
        mac.update(code.as_bytes());
        mac.finalize()
            .into_bytes()
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect()
    }
    fn issue_token(&self, user_id: &str, now: i64) -> Result<String> {
        let claims = Claims {
            sub: user_id.to_owned(),
            exp: now + 900,
            iat: now,
            iss: "taskflow-api".into(),
            aud: "taskflow-ui".into(),
        };
        encode(
            &Header::new(Algorithm::HS256),
            &claims,
            &EncodingKey::from_secret(self.jwt_secret.as_bytes())
                .map_err(|_| AppError::Internal)?,
        )
        .map_err(|_| AppError::Internal)
    }
    fn verify_token(&self, token: &str) -> Result<String> {
        let mut validation = Validation::new(Algorithm::HS256);
        validation.set_required_spec_claims(&["exp", "iss", "aud", "sub"]);
        validation.set_issuer(&["taskflow-api"]);
        validation.set_audience(&["taskflow-ui"]);
        validation.leeway = 0;
        decode::<Claims>(
            token,
            &DecodingKey::from_secret(self.jwt_secret.as_bytes())
                .map_err(|_| AppError::Internal)?,
            &validation,
        )
        .map(|data| data.claims.sub)
        .map_err(|_| AppError::Unauthorized)
    }
}
