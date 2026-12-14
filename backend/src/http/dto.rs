use crate::domain::{Priority, Role, Task, TaskStatus, User};
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
}
#[derive(Serialize)]
pub struct LoginResponse {
    pub login_challenge_id: String,
    pub expires_in: u64,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VerifyRequest {
    pub login_challenge_id: String,
    pub code: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SkipVerificationRequest {
    pub login_challenge_id: String,
}
#[derive(Serialize)]
pub struct UserResponse {
    pub id: String,
    pub name: String,
    pub full_name: String,
    pub email: String,
    pub role: Role,
    pub created_at: i64,
    pub updated_at: i64,
}
impl From<User> for UserResponse {
    fn from(u: User) -> Self {
        Self {
            id: u.id,
            name: u.name.clone(),
            full_name: u.name,
            email: u.email,
            role: u.role,
            created_at: u.created_at,
            updated_at: u.updated_at,
        }
    }
}
#[derive(Serialize)]
pub struct TokenResponse {
    pub access_token: String,
    pub token_type: &'static str,
    pub expires_in: u64,
    pub user: UserResponse,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CreateTaskRequest {
    pub title: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub priority: PriorityRequest,
}
#[derive(Clone, Copy, Default, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PriorityRequest {
    High,
    #[default]
    Medium,
    Low,
}
impl From<PriorityRequest> for Priority {
    fn from(value: PriorityRequest) -> Self {
        match value {
            PriorityRequest::High => Self::High,
            PriorityRequest::Medium => Self::Medium,
            PriorityRequest::Low => Self::Low,
        }
    }
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AssignRequest {
    pub task_ids: Vec<String>,
    pub assignee_id: String,
}
#[derive(Serialize)]
pub struct TaskResponse {
    pub id: String,
    pub title: String,
    pub description: String,
    pub created_by: String,
    pub created_by_id: String,
    pub assigned_to: Option<String>,
    pub assigned_to_id: Option<String>,
    pub status: TaskStatus,
    pub priority: Priority,
    pub created_at: i64,
    pub updated_at: i64,
}
impl From<Task> for TaskResponse {
    fn from(t: Task) -> Self {
        Self {
            id: t.id,
            title: t.title,
            description: t.description,
            created_by: t.created_by.clone(),
            created_by_id: t.created_by,
            assigned_to: t.assigned_to.clone(),
            assigned_to_id: t.assigned_to,
            status: t.status,
            priority: t.priority,
            created_at: t.created_at,
            updated_at: t.updated_at,
        }
    }
}
#[derive(Serialize)]
pub struct CacheMetadata {
    pub hit: bool,
}
#[derive(Serialize)]
pub struct MyTasksResponse {
    pub user: MyTasksUser,
    pub summary: MyTasksSummary,
    pub tasks: Vec<TaskResponse>,
    pub total: usize,
    pub cache: CacheMetadata,
}
#[derive(Deserialize)]
pub struct EmailQuery {
    pub login_challenge_id: String,
}

#[derive(Serialize)]
pub struct MyTasksUser {
    pub email: String,
    pub role: Role,
}
#[derive(Serialize)]
pub struct MyTasksSummary {
    pub total_assigned_tasks: usize,
}
