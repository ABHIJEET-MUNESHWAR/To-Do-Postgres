/*
    Created using RustRover
    Author: Abhijeet Ashok Muneshwar
    Date:   08-12-2025
    Time:   08:37 pm
*/

use crate::config::Settings;
use sqlx::{postgres::PgPoolOptions, PgPool};
use tracing::info;

pub async fn init_pool(settings: &Settings) -> anyhow::Result<PgPool> {
    info!(db = %settings.database_url, "Creating DB pool");
    let pool = PgPoolOptions::new()
        .max_connections(settings.pool_max)
        .connect(&settings.database_url)
        .await?;
    Ok(pool)
}

pub async fn run_migrations(pool: &PgPool) -> anyhow::Result<()> {
    // Uses sqlx::migrate! macro if you included migrations in compile-time.
    // Alternatively, you can use `sqlx::migrate::MigrateDatabase` or invoke external tool.
    sqlx::migrate!("./migrations").run(pool).await?;
    Ok(())
}
