use axum::{
    extract::State,
    Json,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

use crate::domain::entities::User;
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
    pub user: User,
    pub token: String,
}

pub async fn register(
    State(state): State<AppState>,
    Json(payload): Json<RegisterRequest>,
) -> AppResult<Json<AuthResponse>> {
    let user = state.auth_service.register(
        payload.email,
        payload.password,
        payload.full_name,
    )
    .await?;

    let token = state.auth_service.generate_token(user.id, &user.role, &state.config.jwt_secret)?;

    Ok(Json(AuthResponse { user, token }))
}

pub async fn login(
    State(state): State<AppState>,
    Json(payload): Json<LoginRequest>,
) -> AppResult<Json<AuthResponse>> {
    let (user, token) = state.auth_service.login(
        &payload.email,
        &payload.password,
        &state.config.jwt_secret,
    )
    .await?;

    Ok(Json(AuthResponse { user, token }))
}
