use axum::{
    extract::{Path, State},
    response::sse::{Event, KeepAlive, Sse},
};
use futures::stream::{self, Stream};
use std::{convert::Infallible, sync::Arc};
use tokio_stream::StreamExt;
use uuid::Uuid;

use crate::interfaces::http::AppState;

pub async fn events_handler(
    Path(queue_id): Path<Uuid>,
    State(state): State<Arc<AppState>>,
) -> Sse<impl Stream<Item = Result<Event, Infallible>>> {
    let mut rx = state.tx.subscribe();

    let stream = stream::unfold(rx, move |mut rx| async move {
        loop {
            match rx.recv().await {
                Ok(event) => {
                    // Filter events for this specific queue
                    let event_queue_id = match &event {
                        crate::application::events::QueueEvent::TicketJoined { queue_id, .. } => *queue_id,
                        crate::application::events::QueueEvent::TicketCalled { queue_id, .. } => *queue_id,
                        crate::application::events::QueueEvent::TicketUpdated { queue_id, .. } => *queue_id,
                        crate::application::events::QueueEvent::SessionStarted { queue_id, .. } => *queue_id,
                    };

                    if event_queue_id == queue_id {
                        let event_data = serde_json::to_string(&event).unwrap_or_default();
                        return Some((Ok(Event::default().data(event_data)), rx));
                    }
                }
                Err(tokio::sync::broadcast::error::RecvError::Lagged(_)) => continue,
                Err(tokio::sync::broadcast::error::RecvError::Closed) => break,
            }
        }
        None
    });

    Sse::new(stream).keep_alive(KeepAlive::default())
}
