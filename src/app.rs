use std::sync::Mutex;

use actix_web::web;

pub struct AppState {
    pub index: Mutex<i32>,
}

pub async fn index(data: web::Data<AppState>) -> String {
    let mut index = data.index.lock().unwrap();

    *index += 1;

    format!("Current index: {}", index)
}
