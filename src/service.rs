/*
    Created using RustRover
    Author: Abhijeet Ashok Muneshwar
    Date:   08-12-2025
    Time:   08:38 pm
*/
use crate::repo::TodoRepo;
use crate::models::{CreateTodo, UpdateTodo, Todo};
use crate::errors::AppError;
use uuid::Uuid;
use redis::AsyncCommands;
use sqlx::PgPool;
use std::sync::Arc;
use chrono::{DateTime, Utc};

#[derive(Clone)]
pub struct TodoService {
    repo: TodoRepo,
    redis_cli: Arc<redis::Client>,
    pool: PgPool,
}

impl TodoService {
    pub fn new(repo: TodoRepo, redis_cli: redis::Client, pool: PgPool) -> Self {
        Self { repo, redis_cli: Arc::new(redis_cli), pool }
    }

    // Write path
    pub async fn create_todo(&self, input: CreateTodo) -> Result<Todo, AppError> {
        input.validate().map_err(|e| AppError::ValidationError(e.to_string()))?;
        let t = self.repo.create(input).await?;
        // Invalidate cache key for list pages (simple approach)
        let mut conn = self.redis_cli.get_async_connection().await.map_err(|e| AppError::Internal(e.to_string()))?;
        let _: () = redis::cmd("DEL").arg("todos:latest").query_async(&mut conn).await.map_err(|e| AppError::Internal(e.to_string()))?;
        Ok(t)
    }

    // Read path with caching (simple cache for latest page)
    pub async fn list_todos(&self, limit: i64, cursor: Option<DateTime<Utc>>) -> Result<Vec<Todo>, AppError> {
        // caching only for the first page (cursor None)
        if cursor.is_none() {
            let mut conn = self.redis_cli.get_async_connection().await.map_err(|e| AppError::Internal(e.to_string()))?;
            if let Ok(cached): Result<String, _> = conn.get("todos:latest").await {
                if let Ok(vec) = serde_json::from_str::<Vec<Todo>>(&cached) {
                    return Ok(vec);
                }
            }
            let rows = self.repo.list_cursor(limit, cursor).await?;
            let ser = serde_json::to_string(&rows).map_err(|e| AppError::Internal(e.to_string()))?;
            let _: () = conn.set_ex("todos:latest", ser, 30).await.map_err(|e| AppError::Internal(e.to_string()))?;
            Ok(rows)
        } else {
            let rows = self.repo.list_cursor(limit, cursor).await?;
            Ok(rows)
        }
    }

    pub async fn get_todo(&self, id: Uuid) -> Result<Todo, AppError> {
        let t = self.repo.get(id).await.map_err(|e| AppError::DbError(e))?;
        Ok(t)
    }

    pub async fn update_todo(&self, id: Uuid, input: UpdateTodo) -> Result<Todo, AppError> {
        let t = self.repo.update(id, input).await?;
        // invalidate cache
        let mut conn = self.redis_cli.get_async_connection().await.map_err(|e| AppError::Internal(e.to_string()))?;
        let _: () = conn.del("todos:latest").await.map_err(|e| AppError::Internal(e.to_string()))?;
        Ok(t)
    }

    pub async fn delete_todo(&self, id: Uuid) -> Result<(), AppError> {
        let ok = self.repo.delete(id).await?;
        if ok {
            let mut conn = self.redis_cli.get_async_connection().await.map_err(|e| AppError::Internal(e.to_string()))?;
            let _: () = conn.del("todos:latest").await.map_err(|e| AppError::Internal(e.to_string()))?;
            Ok(())
        } else {
            Err(AppError::NotFound)
        }
    }
}
