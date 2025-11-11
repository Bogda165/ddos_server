use actix_web::{web, App, HttpServer};

pub mod app;
pub mod db;
pub mod endpoints;
pub mod metrics;

use app::*;
use db::*;
use endpoints::*;
use metrics::*;

use lazy_static::lazy_static;
use prometheus::{Counter, Gauge, Histogram, Registry};

use crate::endpoints::db::{db_complex_request, db_simple_request};

lazy_static! {
    static ref HTTP_REQUESTS_TOTAL: Counter =
        Counter::new("http_requests_total", "Total number of HTTP requests").unwrap();
    static ref HTTP_REQUESTS_IN_FLIGHT: Gauge = Gauge::new(
        "http_requests_in_flight",
        "Current number of in-flight HTTP requests"
    )
    .unwrap();
    static ref HTTP_REQUEST_DURATION: Histogram =
        Histogram::with_opts(prometheus::HistogramOpts::new(
            "http_request_duration_seconds",
            "HTTP request duration in seconds"
        ))
        .unwrap();
    static ref REGISTRY: Registry = {
        let r = Registry::new();
        r.register(Box::new(HTTP_REQUESTS_TOTAL.clone())).unwrap();
        r.register(Box::new(HTTP_REQUESTS_IN_FLIGHT.clone()))
            .unwrap();
        r.register(Box::new(HTTP_REQUEST_DURATION.clone())).unwrap();
        r
    };
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    env_logger::init_from_env(env_logger::Env::new().default_filter_or("info"));

    let pool = db_init().await;

    let app_state = web::Data::new(AppState { db: pool });

    log::info!("Starting server on http://0.0.0.0:8080");

    HttpServer::new(move || {
        App::new()
            .app_data(app_state.clone())
            .wrap(MetricsMiddleware)
            .service(metrics)
            .service(health_check)
            .service(hard_computation)
            .service(db_complex_request)
            .service(db_simple_request)
            .service(simple_request)
    })
    .bind(("0.0.0.0", 8080))?
    .run()
    .await
}
