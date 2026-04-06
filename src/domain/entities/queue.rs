use serde::{Deserialize, Serialize};
use uuid::Uuid;
use chrono::{DateTime, Utc};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Queue {
    pub id: Uuid,
    pub business_id: Uuid,
    pub name: String,
    pub status: String, // active, paused, closed
    pub public_code: String,
    pub allow_anonymous_join: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}
