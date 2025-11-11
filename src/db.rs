use std::env;

use sqlx::{postgres::PgPoolOptions, Pool, Postgres};

pub async fn setup_database(pool: &Pool<Postgres>) {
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

pub async fn db_init() -> Pool<Postgres> {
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

    pool
}
