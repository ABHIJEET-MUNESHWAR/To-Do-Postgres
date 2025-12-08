/*
    Created using RustRover
    Author: Abhijeet Ashok Muneshwar
    Date:   08-12-2025
    Time:   08:38 pm
*/

use actix_web::{HttpResponse, Responder};
use prometheus::{default_registry, opts, register_histogram_vec, register_int_counter_vec, Encoder, HistogramVec, IntCounterVec, Registry, TextEncoder};
use std::sync::Once;
use tracing_subscriber::{fmt, EnvFilter};

static INIT: Once = Once::new();

pub fn init_tracing(otel_endpoint: Option<String>) -> anyhow::Result<()> {
    INIT.call_once(|| {
        let env = std::env::var("RUST_LOG").unwrap_or_else(|_| "todo=info,actix_web=info".into());
        let filter = EnvFilter::try_new(env).unwrap();
        let fmt_layer = fmt::layer().json();
        tracing_subscriber::registry().with(filter).with(fmt_layer).init();
        // OTEL optional: set up exporter if necessary; omitted for brevity
    });
    Ok(())
}

pub async fn metrics_handler() -> impl Responder {
    let encoder = TextEncoder::new();
    let metric_families = default_registry().gather();
    let mut buffer = Vec::new();
    encoder.encode(&metric_families, &mut buffer).unwrap();
    HttpResponse::Ok()
        .content_type(encoder.format_type())
        .body(buffer)
}
