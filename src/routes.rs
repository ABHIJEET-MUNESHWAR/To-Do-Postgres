/*
    Created using RustRover
    Author: Abhijeet Ashok Muneshwar
    Date:   08-12-2025
    Time:   08:38 pm
*/

use crate::handlers::{create_todo, delete_todo, get_todo, list_todos, update_todo};
use actix_web::web;

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("")
            .route("/healthz", web::get().to(|| async { "ok" }))
            .route("/metrics", web::get().to(super::telemetry::metrics_handler))
            .route("/todos", web::post().to(create_todo))
            .route("/todos", web::get().to(list_todos))
            .route("/todos/{id}", web::get().to(get_todo))
            .route("/todos/{id}", web::put().to(update_todo))
            .route("/todos/{id}", web::delete().to(delete_todo))
    );
}
