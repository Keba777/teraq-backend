use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "data")]
pub enum QueueEvent {
    TicketJoined {
        queue_id: Uuid,
        ticket_id: Uuid,
        number: i32,
        name: String,
    },
    TicketCalled {
        queue_id: Uuid,
        ticket_id: Uuid,
        number: i32,
    },
    TicketUpdated {
        queue_id: Uuid,
        ticket_id: Uuid,
        status: String,
    },
    SessionStarted {
        queue_id: Uuid,
        session_id: Uuid,
    },
}
