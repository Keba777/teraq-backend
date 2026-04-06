use axum::{
    extract::State,
    Json,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

use crate::application::services::business::BusinessService;
use crate::entity::business;
use crate::error::AppResult;
use crate::interfaces::http::AppState;
use crate::interfaces::http::middleware::auth::AuthenticatedUser;

#[derive(Deserialize)]
pub struct CreateBusinessRequest {
    pub name: String,
    pub slug: String,
    pub timezone: String,
}

pub async fn create(
    State(state): State<Arc<AppState>>,
    AuthenticatedUser(claims): AuthenticatedUser,
    Json(payload): Json<CreateBusinessRequest>,
) -> AppResult<Json<business::Model>> {
    let business = BusinessService::create(
        &state.db,
        claims.sub,
        payload.name,
        payload.slug,
        payload.timezone,
    )
    .await?;

    Ok(Json(business))
}

pub async fn list(
    State(state): State<Arc<AppState>>,
    AuthenticatedUser(claims): AuthenticatedUser,
) -> AppResult<Json<Vec<business::Model>>> {
    let businesses = BusinessService::get_by_owner(&state.db, claims.sub).await?;
    Ok(Json(businesses))
}
