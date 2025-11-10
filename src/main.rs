use actix_web::{web, App, HttpResponse, HttpServer, Responder};
use serde::{Deserialize, Serialize};
use sqlx::postgres::PgPoolOptions;
use sqlx::{FromRow, Pool, Postgres};
use std::env;

struct AppState {
    db: Pool<Postgres>,
}

#[derive(Serialize)]
struct SimpleResponse {
    message: String,
    timestamp: i64,
}

#[derive(Serialize, FromRow)]
struct User {
    id: i32,
    username: String,
    email: String,
}

#[derive(Serialize)]
struct ComplexQueryResult {
    total_users: i64,
    users: Vec<User>,
}

#[derive(Serialize)]
struct ComputationResult {
    input: u64,
    result: u64,
    iterations: u64,
    description: String,
}

async fn simple_request() -> impl Responder {
    let response = SimpleResponse {
        message: "Hello! This is a simple request".to_string(),
        timestamp: chrono::Utc::now().timestamp(),
    };
    HttpResponse::Ok().json(response)
}

async fn db_simple_request(data: web::Data<AppState>) -> impl Responder {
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

async fn db_complex_request(data: web::Data<AppState>) -> impl Responder {
    let count_result: Result<(i64,), sqlx::Error> = sqlx::query_as("SELECT COUNT(*) FROM users")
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

async fn hard_computation(query: web::Query<ComputationQuery>) -> impl Responder {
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

#[derive(Deserialize)]
struct ComputationQuery {
    n: Option<u64>,
}

fn compute_nth_prime(n: u64) -> u64 {
    if n == 0 {
        return 2;
    }

    let mut count = 0;
    let mut candidate = 2;

    loop {
        if is_prime(candidate) {
            if count == n {
                return candidate;
            }
            count += 1;
        }
        candidate += 1;
    }
}

fn is_prime(n: u64) -> bool {
    if n < 2 {
        return false;
    }
    if n == 2 {
        return true;
    }
    if n % 2 == 0 {
        return false;
    }

    let limit = (n as f64).sqrt() as u64;
    for i in (3..=limit).step_by(2) {
        if n % i == 0 {
            return false;
        }
    }
    true
}

async fn health_check() -> impl Responder {
    HttpResponse::Ok().json(serde_json::json!({
        "status": "healthy",
        "service": "DDoS resilience test server"
    }))
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    env_logger::init_from_env(env_logger::Env::new().default_filter_or("info"));

    let database_url = env::var("DATABASE_URL")
        .unwrap_or_else(|_| "postgres://postgres:postgres@localhost/testdb".to_string());

    log::info!("Connecting to database...");
    let pool = PgPoolOptions::new()
        .max_connections(10)
        .connect(&database_url)
        .await
        .expect("Failed to create pool");

    log::info!("Database connection established");

    log::info!("Running database setup...");
    setup_database(&pool).await;

    let app_state = web::Data::new(AppState { db: pool });

    log::info!("Starting server on http://0.0.0.0:8080");

    HttpServer::new(move || {
        App::new()
            .app_data(app_state.clone())
            .route("/", web::get().to(health_check))
            .route("/health", web::get().to(health_check))
            .route("/simple", web::get().to(simple_request))
            .route("/db/simple", web::get().to(db_simple_request))
            .route("/db/complex", web::get().to(db_complex_request))
            .route("/compute", web::get().to(hard_computation))
    })
    .bind(("0.0.0.0", 8080))?
    .run()
    .await
}

async fn setup_database(pool: &Pool<Postgres>) {
    let create_table = r#"
        CREATE TABLE IF NOT EXISTS users (
            id SERIAL PRIMARY KEY,
            username VARCHAR(255) NOT NULL,
            email VARCHAR(255) NOT NULL,
            created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
        )
    "#;

    sqlx::query(create_table)
        .execute(pool)
        .await
        .expect("Failed to create users table");

    let count: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM users")
        .fetch_one(pool)
        .await
        .expect("Failed to count users");

    if count.0 == 0 {
        log::info!("Inserting sample data...");
        for i in 1..=100 {
            let username = format!("user{}", i);
            let email = format!("user{}@example.com", i);

            sqlx::query("INSERT INTO users (username, email) VALUES ($1, $2)")
                .bind(&username)
                .bind(&email)
                .execute(pool)
                .await
                .expect("Failed to insert sample data");
        }
        log::info!("Sample data inserted successfully");
    }
}
