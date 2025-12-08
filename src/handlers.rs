/*
    Created using RustRover
    Author: Abhijeet Ashok Muneshwar
    Date:   08-12-2025
    Time:   08:38 pm
*/

use actix_web::{web, HttpResponse};
use crate::service::TodoService;
use crate::models::{CreateTodo, UpdateTodo, Todo};
use crate::errors::AppError;
use uuid::Uuid;
use chrono::{DateTime, Utc};

pub async fn create_todo(svc: web::Data<TodoService>, payload: web::Json<CreateTodo>) -> Result<HttpResponse, AppError> {
    let todo = svc.create_todo(payload.into_inner()).await?;
    Ok(HttpResponse::Ok().json(todo))
}

pub async fn get_todo(svc: web::Data<TodoService>, path: web::Path<Uuid>) -> Result<HttpResponse, AppError> {
    let id = path.into_inner();
    let todo = svc.get_todo(id).await?;
    Ok(HttpResponse::Ok().json(todo))
}

#[derive(serde::Deserialize)]
pub struct ListQuery {
    pub limit: Option<i64>,
    pub cursor: Option<String>, // RFC3339 timestamp string
}

pub async fn list_todos(svc: web::Data<TodoService>, q: web::Query<ListQuery>) -> Result<HttpResponse, AppError> {
    let limit = q.limit.unwrap_or(50);
    let cursor = match &q.cursor {
        Some(s) => Some(DateTime::parse_from_rfc3339(s).map_err(|e| AppError::ValidationError(e.to_string()))?.with_timezone(&Utc)),
        None => None,
    };
    let todos = svc.list_todos(limit, cursor).await?;
    Ok(HttpResponse::Ok().json(todos))
}

pub async fn update_todo(svc: web::Data<TodoService>, path: web::Path<Uuid>, payload: web::Json<UpdateTodo>) -> Result<HttpResponse, AppError> {
    let id = path.into_inner();
    let todo = svc.update_todo(id, payload.into_inner()).await?;
    Ok(HttpResponse::Ok().json(todo))
}

pub async fn delete_todo(svc: web::Data<TodoService>, path: web::Path<Uuid>) -> Result<HttpResponse, AppError> {
    let id = path.into_inner();
    svc.delete_todo(id).await?;
    Ok(HttpResponse::Ok().json(serde_json::json!({"status":"ok"})))
}
