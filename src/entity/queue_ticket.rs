use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "queue_tickets")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: Uuid,
    pub session_id: Uuid,
    pub display_name: String,
    pub phone_number: Option<String>,
    pub ticket_number: i32,
    pub status: String, // waiting, called, served, skipped, left
    pub joined_at: DateTimeWithTimeZone,
    pub called_at: Option<DateTimeWithTimeZone>,
    pub served_at: Option<DateTimeWithTimeZone>,
    pub skipped_at: Option<DateTimeWithTimeZone>,
    pub created_at: DateTimeWithTimeZone,
    pub updated_at: DateTimeWithTimeZone,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    #[sea_orm(belongs_to = "super::queue_session::Entity", from = "Column::SessionId", to = "super::queue_session::Column::Id")]
    Session,
}

impl Related<super::queue_session::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::Session.def()
    }
}

impl ActiveModelBehavior for ActiveModel {}
