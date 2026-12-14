use crate::domain::{Challenge, Result, Task, User};
use async_trait::async_trait;

#[async_trait]
pub trait UserRepository: Send + Sync {
    async fn by_email(&self, email: &str) -> Result<Option<User>>;
    async fn by_id(&self, id: &str) -> Result<Option<User>>;
    async fn staff(&self) -> Result<Vec<User>>;
    async fn seed(&self, users: &[User]) -> Result<()>;
}
#[async_trait]
pub trait ChallengeRepository: Send + Sync {
    async fn create(&self, challenge: &Challenge) -> Result<()>;
    // Verification, attempt accounting and consumption must be one atomic operation.
    async fn consume(&self, id: &str, digest: &str, now: i64) -> Result<String>;
    // Only exposed through a development-only route after password login.
    async fn consume_for_development(&self, id: &str, now: i64) -> Result<String>;
    async fn revoke(&self, id: &str) -> Result<()>;
}
#[async_trait]
pub trait TaskRepository: Send + Sync {
    async fn create(&self, task: &Task) -> Result<()>;
    async fn all(&self) -> Result<Vec<Task>>;
    async fn assigned(&self, user_id: &str) -> Result<Vec<Task>>;
    async fn assign(&self, task_ids: &[String], assignee: &str, now: i64) -> Result<Vec<String>>;
}
#[async_trait]
pub trait Mailer: Send + Sync {
    async fn send_code(&self, email: &str, challenge_id: &str, code: &str) -> Result<()>;
}
pub trait Security: Send + Sync {
    fn hash_password(&self, password: &str) -> Result<String>;
    fn verify_password(&self, password: &str, hash: &str) -> bool;
    fn code_digest(&self, challenge: &str, code: &str) -> String;
    fn issue_token(&self, user_id: &str, now: i64) -> Result<String>;
    fn verify_token(&self, token: &str) -> Result<String>;
}
pub trait TaskCache: Send + Sync {
    fn get(&self, user: &str) -> Option<Vec<Task>>;
    fn put(&self, user: &str, tasks: Vec<Task>);
    fn invalidate(&self, user: &str);
}
