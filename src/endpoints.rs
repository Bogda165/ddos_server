use actix_web::{get, web, HttpResponse, Responder};
use prometheus::{Encoder, TextEncoder};

use crate::{
    app::{
        compute_nth_prime, AppState, ComplexQueryResult, ComputationQuery, ComputationResult,
        SimpleResponse, User,
    },
    REGISTRY,
};

#[get("/metrics")]
pub async fn metrics() -> HttpResponse {
    let encoder = TextEncoder::new();
    let metric_families = REGISTRY.gather();
    let mut buffer = vec![];
    encoder.encode(&metric_families, &mut buffer).unwrap();
    HttpResponse::Ok()
        .content_type(encoder.format_type())
        .body(buffer)
}

#[get("/health")]
pub async fn health_check() -> impl Responder {
    HttpResponse::Ok().json(serde_json::json!({
        "status": "healthy",
        "service": "DDoS resilience test server"
    }))
}

#[get("/compute")]
pub async fn hard_computation(query: web::Query<ComputationQuery>) -> impl Responder {
    let n = query.n.unwrap_or(10000);

    let result = compute_nth_prime(n);

    let response = ComputationResult {
        input: n,
        result,
        iterations: n,
        description: format!("Computed the {}th prime number using trial division", n),
    };

    HttpResponse::Ok().json(response)
}

#[get("/simple")]
pub async fn simple_request() -> impl Responder {
    let response = SimpleResponse {
        message: "Hello! This is a simple request".to_string(),
        timestamp: chrono::Utc::now().timestamp(),
    };
    HttpResponse::Ok().json(response)
}

pub mod db {
    use super::*;

    #[get("/db/simple")]
    pub async fn db_simple_request(data: web::Data<AppState>) -> impl Responder {
        let result = sqlx::query_as::<_, User>("SELECT id, username, email FROM users LIMIT 5")
            .fetch_all(&data.db)
            .await;

        match result {
            Ok(users) => HttpResponse::Ok().json(users),
            Err(e) => HttpResponse::InternalServerError().json(serde_json::json!({
                "error": format!("Database error: {}", e)
            })),
        }
    }

    #[get("/db/compex")]
    pub async fn db_complex_request(data: web::Data<AppState>) -> impl Responder {
        let count_result: Result<(i64,), sqlx::Error> =
            sqlx::query_as("SELECT COUNT(*) FROM users")
                .fetch_one(&data.db)
                .await;

        let total_users = match count_result {
            Ok((count,)) => count,
            Err(_) => 0,
        };

        let users_result = sqlx::query_as::<_, User>(
            r#"
            SELECT id, username, email
            FROM users
            WHERE LENGTH(username) > 3
            ORDER BY id DESC
            LIMIT 10
            "#,
        )
        .fetch_all(&data.db)
        .await;

        match users_result {
            Ok(users) => {
                let response = ComplexQueryResult { total_users, users };
                HttpResponse::Ok().json(response)
            }
            Err(e) => HttpResponse::InternalServerError().json(serde_json::json!({
                "error": format!("Database error: {}", e)
            })),
        }
    }
}
