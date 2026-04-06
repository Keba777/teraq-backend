use axum::{
    extract::State,
    Json,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

use crate::application::services::auth::AuthService;
use crate::entity::user;
use crate::error::AppResult;
use crate::interfaces::http::AppState;

#[derive(Deserialize)]
pub struct RegisterRequest {
    pub email: String,
    pub password: String,
    pub full_name: String,
}

#[derive(Deserialize)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
}

#[derive(Serialize)]
pub struct AuthResponse {
    pub user: user::Model,
    pub token: String,
}

pub async fn register(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<RegisterRequest>,
) -> AppResult<Json<AuthResponse>> {
    let user = AuthService::register(
        &state.db,
        payload.email,
        payload.password,
        payload.full_name,
    )
    .await?;

    let token = AuthService::generate_token(user.id, &user.role, &state.config.jwt_secret)?;

    Ok(Json(AuthResponse { user, token }))
}

pub async fn login(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<LoginRequest>,
) -> AppResult<Json<AuthResponse>> {
    let (user, token) = AuthService::login(
        &state.db,
        &payload.email,
        &payload.password,
        &state.config.jwt_secret,
    )
    .await?;

    Ok(Json(AuthResponse { user, token }))
}
