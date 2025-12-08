mod config;
mod db;
mod repo;
mod service;
mod models;
mod handlers;
mod routes;
mod telemetry;
mod errors;

use crate::config::Settings;
use crate::repo::TodoRepo;
use crate::service::TodoService;
use actix_web::{web, App, HttpServer};
use redis::Client as RedisClient;
use sqlx::PgPool;
use std::sync::Arc;
use tracing::info;

#[actix_web::main]
async fn main() -> anyhow::Result<()> {
    let settings = Settings::from_env();
    telemetry::init_tracing(settings.otel_endpoint.clone())?;
    info!("Starting with settings: {:?}", settings);

    let pool: PgPool = db::init_pool(&settings).await?;
    db::run_migrations(&pool).await?;
    let repo = TodoRepo::new(pool.clone());

    let redis_cli = RedisClient::open(settings.redis_url.as_str())?;
    let svc = TodoService::new(repo, redis_cli, pool.clone());

    let svc_data = web::Data::new(svc);

    HttpServer::new(move || {
        App::new()
            .app_data(svc_data.clone())
            .configure(routes::config)
    })
        .bind(&settings.bind_addr)?
        .run()
        .await?;
    Ok(())
}
