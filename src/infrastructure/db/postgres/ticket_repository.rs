use crate::domain::entities::QueueTicket;
use crate::domain::repositories::TicketRepository;
use crate::entity::queue_ticket;
use crate::error::AppResult;
use async_trait::async_trait;
use sea_orm::*;
use uuid::Uuid;
use chrono::Utc;

pub struct PostgresTicketRepository {
    db: DatabaseConnection,
}

impl PostgresTicketRepository {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }
}

#[async_trait]
impl TicketRepository for PostgresTicketRepository {
    async fn find_by_id(&self, id: Uuid) -> AppResult<Option<QueueTicket>> {
        let model = queue_ticket::Entity::find_by_id(id).one(&self.db).await?;
        Ok(model.map(|m| QueueTicket {
            id: m.id,
            session_id: m.session_id,
            display_name: m.display_name,
            phone_number: m.phone_number,
            ticket_number: m.ticket_number,
            status: m.status,
            joined_at: m.joined_at.into(),
            called_at: m.called_at.map(|d| d.into()),
            served_at: m.served_at.map(|d| d.into()),
            skipped_at: m.skipped_at.map(|d| d.into()),
            created_at: m.created_at.into(),
            updated_at: m.updated_at.into(),
        }))
    }

    async fn find_by_session(&self, session_id: Uuid) -> AppResult<Vec<QueueTicket>> {
        let models = queue_ticket::Entity::find()
            .filter(queue_ticket::Column::SessionId.eq(session_id))
            .order_by_asc(queue_ticket::Column::TicketNumber)
            .all(&self.db)
            .await?;
        Ok(models.into_iter().map(|m| QueueTicket {
            id: m.id,
            session_id: m.session_id,
            display_name: m.display_name,
            phone_number: m.phone_number,
            ticket_number: m.ticket_number,
            status: m.status,
            joined_at: m.joined_at.into(),
            called_at: m.called_at.map(|d| d.into()),
            served_at: m.served_at.map(|d| d.into()),
            skipped_at: m.skipped_at.map(|d| d.into()),
            created_at: m.created_at.into(),
            updated_at: m.updated_at.into(),
        }).collect())
    }

    async fn find_active_tickets_by_session(&self, session_id: Uuid) -> AppResult<Vec<QueueTicket>> {
        let models = queue_ticket::Entity::find()
            .filter(queue_ticket::Column::SessionId.eq(session_id))
            .filter(queue_ticket::Column::Status.is_in(["waiting", "called"]))
            .order_by_asc(queue_ticket::Column::TicketNumber)
            .all(&self.db)
            .await?;
        Ok(models.into_iter().map(|m| QueueTicket {
            id: m.id,
            session_id: m.session_id,
            display_name: m.display_name,
            phone_number: m.phone_number,
            ticket_number: m.ticket_number,
            status: m.status,
            joined_at: m.joined_at.into(),
            called_at: m.called_at.map(|d| d.into()),
            served_at: m.served_at.map(|d| d.into()),
            skipped_at: m.skipped_at.map(|d| d.into()),
            created_at: m.created_at.into(),
            updated_at: m.updated_at.into(),
        }).collect())
    }

    async fn find_next_waiting_ticket_by_session(&self, session_id: Uuid) -> AppResult<Option<QueueTicket>> {
        let model = queue_ticket::Entity::find()
            .filter(queue_ticket::Column::SessionId.eq(session_id))
            .filter(queue_ticket::Column::Status.eq("waiting"))
            .order_by_asc(queue_ticket::Column::TicketNumber)
            .one(&self.db)
            .await?;
        Ok(model.map(|m| QueueTicket {
            id: m.id,
            session_id: m.session_id,
            display_name: m.display_name,
            phone_number: m.phone_number,
            ticket_number: m.ticket_number,
            status: m.status,
            joined_at: m.joined_at.into(),
            called_at: m.called_at.map(|d| d.into()),
            served_at: m.served_at.map(|d| d.into()),
            skipped_at: m.skipped_at.map(|d| d.into()),
            created_at: m.created_at.into(),
            updated_at: m.updated_at.into(),
        }))
    }

    async fn create(&self, t: QueueTicket) -> AppResult<QueueTicket> {
        let now = Utc::now().fixed_offset();
        let active_model = queue_ticket::ActiveModel {
            id: Set(t.id),
            session_id: Set(t.session_id),
            display_name: Set(t.display_name),
            phone_number: Set(t.phone_number),
            ticket_number: Set(t.ticket_number),
            status: Set(t.status),
            joined_at: Set(t.joined_at.fixed_offset()),
            created_at: Set(now),
            updated_at: Set(now),
            ..Default::default()
        };

        let m = active_model.insert(&self.db).await?;
        Ok(QueueTicket {
            id: m.id,
            session_id: m.session_id,
            display_name: m.display_name,
            phone_number: m.phone_number,
            ticket_number: m.ticket_number,
            status: m.status,
            joined_at: m.joined_at.into(),
            called_at: m.called_at.map(|d| d.into()),
            served_at: m.served_at.map(|d| d.into()),
            skipped_at: m.skipped_at.map(|d| d.into()),
            created_at: m.created_at.into(),
            updated_at: m.updated_at.into(),
        })
    }

    async fn update(&self, t: QueueTicket) -> AppResult<QueueTicket> {
        let now = Utc::now().fixed_offset();
        let active_model = queue_ticket::ActiveModel {
            id: Set(t.id),
            status: Set(t.status),
            called_at: Set(t.called_at.map(|d| d.fixed_offset())),
            served_at: Set(t.served_at.map(|d| d.fixed_offset())),
            skipped_at: Set(t.skipped_at.map(|d| d.fixed_offset())),
            updated_at: Set(now),
            ..Default::default()
        };

        let m = active_model.update(&self.db).await?;
        Ok(QueueTicket {
            id: m.id,
            session_id: m.session_id,
            display_name: m.display_name,
            phone_number: m.phone_number,
            ticket_number: m.ticket_number,
            status: m.status,
            joined_at: m.joined_at.into(),
            called_at: m.called_at.map(|d| d.into()),
            served_at: m.served_at.map(|d| d.into()),
            skipped_at: m.skipped_at.map(|d| d.into()),
            created_at: m.created_at.into(),
            updated_at: m.updated_at.into(),
        })
    }

    async fn get_last_ticket_number(&self, session_id: Uuid) -> AppResult<i32> {
        let res = queue_ticket::Entity::find()
            .filter(queue_ticket::Column::SessionId.eq(session_id))
            .order_by_desc(queue_ticket::Column::TicketNumber)
            .one(&self.db)
            .await?;
        
        Ok(res.map(|m| m.ticket_number).unwrap_or(0))
    }
}
