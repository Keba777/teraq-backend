use axum::{
    extract::State,
    Json,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

use crate::domain::entities::Business;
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
    State(state): State<AppState>,
    AuthenticatedUser(claims): AuthenticatedUser,
    Json(payload): Json<CreateBusinessRequest>,
) -> AppResult<Json<Business>> {
    let business = state.business_service.create(
        claims.sub,
        payload.name,
        payload.slug,
        payload.timezone,
    )
    .await?;

    Ok(Json(business))
}

pub async fn list(
    State(state): State<AppState>,
    AuthenticatedUser(claims): AuthenticatedUser,
) -> AppResult<Json<Vec<Business>>> {
    let businesses = state.business_service.get_by_owner(claims.sub).await?;
    Ok(Json(businesses))
}
