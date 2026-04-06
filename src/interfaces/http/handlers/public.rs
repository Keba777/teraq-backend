use axum::{
    extract::{Path, State},
    Json,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use uuid::Uuid;

use crate::application::services::queue::QueueService;
use crate::application::services::ticket::TicketService;
use crate::entity::{queue, queue_ticket};
use crate::error::AppResult;
use crate::interfaces::http::AppState;

#[derive(Serialize)]
pub struct PublicQueueResponse {
    pub queue: queue::Model,
    pub active_session_id: Option<Uuid>,
}

pub async fn get_queue_by_code(
    Path(code): Path<String>,
    State(state): State<Arc<AppState>>,
) -> AppResult<Json<PublicQueueResponse>> {
    let queue = QueueService::get_by_public_code(&state.db, &code).await?;
    let session = QueueService::get_active_session(&state.db, queue.id).await?;
    
    Ok(Json(PublicQueueResponse {
        queue,
        active_session_id: session.map(|s| s.id),
    }))
}

#[derive(Deserialize)]
pub struct JoinQueueRequest {
    pub display_name: String,
    pub phone_number: Option<String>,
}

pub async fn join_session(
    Path(session_id): Path<Uuid>,
    State(state): State<Arc<AppState>>,
    Json(payload): Json<JoinQueueRequest>,
) -> AppResult<Json<queue_ticket::Model>> {
    let ticket = TicketService::join(
        &state.db,
        &state.tx,
        session_id,
        payload.display_name,
        payload.phone_number,
    )
    .await?;
    
    Ok(Json(ticket))
}

#[derive(Serialize)]
pub struct TicketStatusResponse {
    pub ticket: queue_ticket::Model,
    pub ahead_count: i64,
}

pub async fn get_ticket_status(
    Path(ticket_id): Path<Uuid>,
    State(state): State<Arc<AppState>>,
) -> AppResult<Json<TicketStatusResponse>> {
    let (ticket, ahead_count) = TicketService::get_ticket_status(&state.db, ticket_id).await?;
    
    Ok(Json(TicketStatusResponse {
        ticket,
        ahead_count,
    }))
}
