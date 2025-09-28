use axum::{Router, extract::State, http::StatusCode, routing::get};

use crate::{AppStateType, ArgState};

pub fn routes() -> Router<AppStateType> {
    Router::new()
        .nest("/health", test_endpoints())
        .nest("/users", user_endpoints())
}

pub fn test_endpoints() -> Router<AppStateType> {
    Router::new().route("/", get(health_check))
}
pub fn user_endpoints() -> Router<AppStateType> {
    Router::new().route("/", get(get_users))
}

async fn health_check(State(state): ArgState) -> Result<String, StatusCode> {
    let state_guard = state.lock().await;
    let db = state_guard.db.clone();

    Ok(format!("Ok {db}"))
}

async fn get_users(State(state): ArgState) -> Result<String, StatusCode> {
    let state_guard = state.lock().await;
    let db = state_guard.db.clone();

    Ok(format!("Users {db}"))
}
