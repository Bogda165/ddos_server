use serde::{Deserialize, Serialize};

use sqlx::{FromRow, Pool, Postgres};

pub struct AppState {
    pub db: Pool<Postgres>,
}

#[derive(Serialize)]
pub struct SimpleResponse {
    pub message: String,
    pub timestamp: i64,
}

#[derive(Serialize, FromRow)]
pub struct User {
    pub id: i32,
    pub username: String,
    pub email: String,
}

#[derive(Serialize)]
pub struct ComplexQueryResult {
    pub total_users: i64,
    pub users: Vec<User>,
}

#[derive(Serialize)]
pub struct ComputationResult {
    pub input: u64,
    pub result: u64,
    pub iterations: u64,
    pub description: String,
}

#[derive(Deserialize)]
pub struct ComputationQuery {
    pub n: Option<u64>,
}

pub fn compute_nth_prime(n: u64) -> u64 {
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

pub fn is_prime(n: u64) -> bool {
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
