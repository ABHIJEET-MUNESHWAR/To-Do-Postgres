/*
    Created using RustRover
    Author: Abhijeet Ashok Muneshwar
    Date:   08-12-2025
    Time:   08:37 pm
*/

use dotenvy::dotenv;
use std::env;

#[derive(Clone, Debug)]
pub struct Settings {
    pub database_url: String,
    pub bind_addr: String,
    pub pool_max: u32,
    pub redis_url: String,
    pub otel_endpoint: Option<String>,
}

impl Settings {
    pub fn from_env() -> Self {
        dotenv().ok();
        let database_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set");
        let bind_addr = env::var("BIND_ADDR").unwrap_or_else(|_| "0.0.0.0:8080".into());
        let pool_max = env::var("POOL_MAX").ok().and_then(|s| s.parse().ok()).unwrap_or(12);
        let redis_url = env::var("REDIS_URL").unwrap_or_else(|_| "redis://127.0.0.1/".into());
        let otel_endpoint = env::var("OTEL_EXPORTER_OTLP_ENDPOINT").ok();

        Settings { database_url, bind_addr, pool_max, redis_url, otel_endpoint }
    }
}
