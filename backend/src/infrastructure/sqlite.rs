use crate::{
    application::ports::{ChallengeRepository, TaskRepository, UserRepository},
    domain::{AppError, Challenge, Priority, Result, Role, Task, TaskStatus, User},
};
use async_trait::async_trait;
use sqlx::{
    Row, SqlitePool,
    sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions, SqliteRow},
};
use std::{str::FromStr, time::Duration};

#[derive(Clone)]
pub struct SqliteStore {
    pub pool: SqlitePool,
}
fn db_error(error: sqlx::Error) -> AppError {
    tracing::error!(%error, "database operation failed");
    AppError::Internal
}
fn user(row: SqliteRow) -> Result<User> {
    Ok(User {
        id: row.get("id"),
        name: row.get("name"),
        email: row.get("email"),
        password_hash: row.get("password_hash"),
        role: Role::parse(row.get("role"))?,
        created_at: row.get("created_at"),
        updated_at: row.get("updated_at"),
    })
}
fn task(row: SqliteRow) -> Result<Task> {
    Ok(Task {
        id: row.get("id"),
        title: row.get("title"),
        description: row.get("description"),
        created_by: row.get("created_by"),
        assigned_to: row.get("assigned_to"),
        status: TaskStatus::parse(row.get("status"))?,
        priority: Priority::parse(row.get("priority"))?,
        created_at: row.get("created_at"),
        updated_at: row.get("updated_at"),
    })
}
impl SqliteStore {
    pub async fn connect(url: &str) -> Result<Self> {
        let options = SqliteConnectOptions::from_str(url)
            .map_err(db_error)?
            .create_if_missing(true)
            .foreign_keys(true)
            .journal_mode(SqliteJournalMode::Wal)
            .busy_timeout(Duration::from_secs(5));
        let pool = SqlitePoolOptions::new()
            .max_connections(5)
            .connect_with(options)
            .await
            .map_err(db_error)?;
        Ok(Self { pool })
    }
    pub async fn migrate(&self) -> Result<()> {
        sqlx::migrate!().run(&self.pool).await.map_err(|e| {
            tracing::error!(error=%e, "migration failed");
            AppError::Internal
        })
    }
}
#[async_trait]
impl UserRepository for SqliteStore {
    async fn by_email(&self, email: &str) -> Result<Option<User>> {
        sqlx::query("SELECT * FROM users WHERE email = ?")
            .bind(email)
            .fetch_optional(&self.pool)
            .await
            .map_err(db_error)?
            .map(user)
            .transpose()
    }
    async fn by_id(&self, id: &str) -> Result<Option<User>> {
        sqlx::query("SELECT * FROM users WHERE id = ?")
            .bind(id)
            .fetch_optional(&self.pool)
            .await
            .map_err(db_error)?
            .map(user)
            .transpose()
    }
    async fn staff(&self) -> Result<Vec<User>> {
        sqlx::query("SELECT * FROM users WHERE role = 'staff' ORDER BY name, id")
            .fetch_all(&self.pool)
            .await
            .map_err(db_error)?
            .into_iter()
            .map(user)
            .collect()
    }
    async fn seed(&self, users: &[User]) -> Result<()> {
        let mut tx = self.pool.begin().await.map_err(db_error)?;
        for u in users {
            sqlx::query("INSERT INTO users (id,name,email,password_hash,role,created_at,updated_at) VALUES (?,?,?,?,?,?,?) ON CONFLICT(email) DO NOTHING")
                .bind(&u.id).bind(&u.name).bind(&u.email).bind(&u.password_hash).bind(u.role.as_str()).bind(u.created_at).bind(u.updated_at).execute(&mut *tx).await.map_err(db_error)?;
        }
        tx.commit().await.map_err(db_error)?;
        Ok(())
    }
}
#[async_trait]
impl ChallengeRepository for SqliteStore {
    async fn create(&self, c: &Challenge) -> Result<()> {
        let mut tx = self.pool.begin().await.map_err(db_error)?;
        sqlx::query(
            "DELETE FROM login_challenges WHERE expires_at <= ? OR consumed_at IS NOT NULL",
        )
        .bind(chrono::Utc::now().timestamp())
        .execute(&mut *tx)
        .await
        .map_err(db_error)?;
        sqlx::query(
            "UPDATE login_challenges SET consumed_at = ? WHERE user_id = ? AND consumed_at IS NULL",
        )
        .bind(chrono::Utc::now().timestamp())
        .bind(&c.user_id)
        .execute(&mut *tx)
        .await
        .map_err(db_error)?;
        sqlx::query(
            "INSERT INTO login_challenges (id,user_id,code_digest,expires_at) VALUES (?,?,?,?)",
        )
        .bind(&c.id)
        .bind(&c.user_id)
        .bind(&c.code_digest)
        .bind(c.expires_at)
        .execute(&mut *tx)
        .await
        .map_err(db_error)?;
        tx.commit().await.map_err(db_error)?;
        Ok(())
    }
    async fn consume(&self, id: &str, digest: &str, now: i64) -> Result<String> {
        // A single write statement commits failed attempts too. Two concurrent
        // valid requests cannot both consume the same challenge.
        let row = sqlx::query("UPDATE login_challenges SET failed_attempts = failed_attempts + CASE WHEN code_digest = ? THEN 0 ELSE 1 END, consumed_at = CASE WHEN code_digest = ? THEN ? ELSE NULL END WHERE id = ? AND consumed_at IS NULL AND expires_at > ? AND failed_attempts < 5 RETURNING user_id, consumed_at")
            .bind(digest).bind(digest).bind(now).bind(id).bind(now).fetch_optional(&self.pool).await.map_err(db_error)?;
        match row {
            Some(row) if row.get::<Option<i64>, _>("consumed_at").is_some() => {
                Ok(row.get("user_id"))
            }
            _ => Err(AppError::Unauthorized),
        }
    }
    async fn consume_for_development(&self, id: &str, now: i64) -> Result<String> {
        // Atomic and single-use, with the same expiry and attempt limit as code verification.
        sqlx::query("UPDATE login_challenges SET consumed_at = ? WHERE id = ? AND consumed_at IS NULL AND expires_at > ? AND failed_attempts < 5 RETURNING user_id")
            .bind(now)
            .bind(id)
            .bind(now)
            .fetch_optional(&self.pool)
            .await
            .map_err(db_error)?
            .map(|row| row.get("user_id"))
            .ok_or(AppError::Unauthorized)
    }
    async fn revoke(&self, id: &str) -> Result<()> {
        sqlx::query("DELETE FROM login_challenges WHERE id = ?")
            .bind(id)
            .execute(&self.pool)
            .await
            .map_err(db_error)?;
        Ok(())
    }
}
#[async_trait]
impl TaskRepository for SqliteStore {
    async fn create(&self, t: &Task) -> Result<()> {
        sqlx::query("INSERT INTO tasks (id,title,description,created_by,assigned_to,status,priority,created_at,updated_at) VALUES (?,?,?,?,?,?,?,?,?)").bind(&t.id).bind(&t.title).bind(&t.description).bind(&t.created_by).bind(&t.assigned_to).bind(t.status.as_str()).bind(t.priority.as_str()).bind(t.created_at).bind(t.updated_at).execute(&self.pool).await.map_err(db_error)?;
        Ok(())
    }
    async fn all(&self) -> Result<Vec<Task>> {
        Ok(sqlx::query("SELECT * FROM tasks ORDER BY rowid")
            .fetch_all(&self.pool)
            .await
            .map_err(db_error)?
            .into_iter()
            .map(task)
            .collect::<Result<Vec<_>>>()?)
    }
    async fn assigned(&self, user_id: &str) -> Result<Vec<Task>> {
        Ok(
            sqlx::query("SELECT * FROM tasks WHERE assigned_to = ? ORDER BY rowid")
                .bind(user_id)
                .fetch_all(&self.pool)
                .await
                .map_err(db_error)?
                .into_iter()
                .map(task)
                .collect::<Result<Vec<_>>>()?,
        )
    }
    async fn assign(&self, ids: &[String], assignee: &str, now: i64) -> Result<Vec<String>> {
        let mut tx = self.pool.begin().await.map_err(db_error)?;
        let mut previous = vec![];
        for id in ids {
            // A no-op write acquires the SQLite write lock before reading old owners.
            let updated = sqlx::query("UPDATE tasks SET updated_at = updated_at WHERE id = ?")
                .bind(id)
                .execute(&mut *tx)
                .await
                .map_err(db_error)?;
            if updated.rows_affected() == 0 {
                return Err(AppError::NotFound);
            }
            let old: Option<String> =
                sqlx::query_scalar("SELECT assigned_to FROM tasks WHERE id = ?")
                    .bind(id)
                    .fetch_one(&mut *tx)
                    .await
                    .map_err(db_error)?;
            if let Some(old) = old {
                previous.push(old);
            }
            sqlx::query("UPDATE tasks SET assigned_to = ?, updated_at = ? WHERE id = ?")
                .bind(assignee)
                .bind(now)
                .bind(id)
                .execute(&mut *tx)
                .await
                .map_err(db_error)?;
        }
        tx.commit().await.map_err(db_error)?;
        Ok(previous)
    }
}
