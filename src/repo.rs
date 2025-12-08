/*
    Created using RustRover
    Author: Abhijeet Ashok Muneshwar
    Date:   08-12-2025
    Time:   08:37 pm
*/
use crate::models::{CreateTodo, Todo, UpdateTodo};
use chrono::Utc;
use sqlx::PgPool;
use uuid::Uuid;

#[derive(Clone)]
pub struct TodoRepo {
    pool: PgPool,
}

impl TodoRepo {
    pub fn new(pool: PgPool) -> Self { Self { pool } }

    pub async fn create(&self, input: CreateTodo) -> Result<Todo, sqlx::Error> {
        let row = sqlx::query_as!(
            Todo,
            r#"
            INSERT INTO todos (title, description)
            VALUES ($1, $2)
            RETURNING id, title, description, completed, created_at, updated_at
            "#,
            input.title,
            input.description
        )
            .fetch_one(&self.pool)
            .await?;
        Ok(row)
    }

    pub async fn get(&self, id: Uuid) -> Result<Todo, sqlx::Error> {
        let row = sqlx::query_as!(
            Todo,
            r#"
            SELECT id, title, description, completed, created_at, updated_at
            FROM todos WHERE id = $1
            "#,
            id
        )
            .fetch_one(&self.pool)
            .await?;
        Ok(row)
    }

    pub async fn list_cursor(&self, limit: i64, cursor: Option<chrono::DateTime<Utc>>) -> Result<Vec<Todo>, sqlx::Error> {
        if let Some(c) = cursor {
            let rows = sqlx::query_as!(
                Todo,
                r#"
                SELECT id, title, description, completed, created_at, updated_at
                FROM todos
                WHERE created_at < $1
                ORDER BY created_at DESC
                LIMIT $2
                "#,
                c,
                limit
            )
                .fetch_all(&self.pool)
                .await?;
            Ok(rows)
        } else {
            let rows = sqlx::query_as!(
                Todo,
                r#"
                SELECT id, title, description, completed, created_at, updated_at
                FROM todos
                ORDER BY created_at DESC
                LIMIT $1
                "#,
                limit
            )
                .fetch_all(&self.pool)
                .await?;
            Ok(rows)
        }
    }

    pub async fn update(&self, id: Uuid, input: UpdateTodo) -> Result<Todo, sqlx::Error> {
        let mut tx = self.pool.begin().await?;
        let existing = sqlx::query_as!(
            Todo,
            "SELECT id, title, description, completed, created_at, updated_at FROM todos WHERE id=$1",
            id
        )
            .fetch_one(&mut *tx)
            .await?;

        let title = input.title.unwrap_or(existing.title);
        let description = input.description.or(existing.description);
        let completed = input.completed.unwrap_or(existing.completed);

        let updated = sqlx::query_as!(
            Todo,
            r#"
            UPDATE todos SET title = $1, description = $2, completed = $3, updated_at = now()
            WHERE id = $4
            RETURNING id, title, description, completed, created_at, updated_at
            "#,
            title,
            description,
            completed,
            id
        )
            .fetch_one(&mut *tx)
            .await?;

        tx.commit().await?;
        Ok(updated)
    }

    pub async fn delete(&self, id: Uuid) -> Result<bool, sqlx::Error> {
        let res = sqlx::query!("DELETE FROM todos WHERE id = $1", id)
            .execute(&self.pool)
            .await?;
        Ok(res.rows_affected() > 0)
    }
}
