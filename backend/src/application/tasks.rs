use super::ports::{TaskCache, TaskRepository, UserRepository};
use crate::domain::{AppError, Priority, Result, Role, Task, TaskStatus, User, validate_task};
use std::sync::Arc;
use tokio::sync::Mutex;
use uuid::Uuid;

pub struct TaskService {
    pub tasks: Arc<dyn TaskRepository>,
    pub users: Arc<dyn UserRepository>,
    pub cache: Arc<dyn TaskCache>,
    // One process owns this cache. Serialize reads with assignment + invalidation
    // so an in-flight read cannot repopulate an entry with old assignments.
    pub gate: Mutex<()>,
}
impl TaskService {
    pub async fn create(
        &self,
        actor: &User,
        title: String,
        description: String,
        priority: Priority,
    ) -> Result<Task> {
        actor.require_admin()?;
        let title = title.trim().to_owned();
        validate_task(&title, &description)?;
        let now = chrono::Utc::now().timestamp();
        let task = Task {
            id: Uuid::new_v4().to_string(),
            title,
            description,
            created_by: actor.id.clone(),
            assigned_to: None,
            status: TaskStatus::Todo,
            priority,
            created_at: now,
            updated_at: now,
        };
        self.tasks.create(&task).await?;
        tracing::info!(event = "task_created", task_id = %task.id, actor = %actor.id);
        Ok(task)
    }
    pub async fn all(&self, actor: &User) -> Result<Vec<Task>> {
        actor.require_admin()?;
        self.tasks.all().await
    }
    pub async fn staff(&self, actor: &User) -> Result<Vec<User>> {
        actor.require_admin()?;
        self.users.staff().await
    }
    pub async fn assign(&self, actor: &User, ids: Vec<String>, assignee: &str) -> Result<()> {
        actor.require_admin()?;
        if ids.is_empty()
            || ids.len() > 100
            || ids.iter().any(|id| Uuid::parse_str(id).is_err())
            || ids.iter().collect::<std::collections::HashSet<_>>().len() != ids.len()
        {
            return Err(AppError::Validation(
                "Select 1–100 distinct valid task IDs.".into(),
            ));
        }
        let user = self
            .users
            .by_id(assignee)
            .await?
            .ok_or(AppError::NotFound)?;
        if user.role != Role::Staff {
            return Err(AppError::Validation(
                "Tasks must be assigned to a staff user.".into(),
            ));
        }
        let _guard = self.gate.lock().await;
        let previous = self
            .tasks
            .assign(&ids, assignee, chrono::Utc::now().timestamp())
            .await?;
        for id in previous {
            self.cache.invalidate(&id);
        }
        self.cache.invalidate(assignee);
        tracing::info!(event = "tasks_assigned", actor = %actor.id, assignee, count = ids.len());
        Ok(())
    }
    pub async fn mine(&self, actor: &User) -> Result<(Vec<Task>, bool)> {
        let _guard = self.gate.lock().await;
        if let Some(tasks) = self.cache.get(&actor.id) {
            return Ok((tasks, true));
        }
        let tasks = self.tasks.assigned(&actor.id).await?;
        self.cache.put(&actor.id, tasks.clone());
        Ok((tasks, false))
    }
}
