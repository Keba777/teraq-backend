use sea_orm::*;
use uuid::Uuid;
use chrono::Utc;
use tokio::sync::broadcast;

use crate::entity::{queue_ticket, queue_session};
use crate::error::{AppError, AppResult};
use crate::application::events::QueueEvent;

pub struct TicketService;

impl TicketService {
    pub async fn join(
        db: &DatabaseConnection,
        tx: &broadcast::Sender<QueueEvent>,
        session_id: Uuid,
        display_name: String,
        phone_number: Option<String>,
    ) -> AppResult<queue_ticket::Model> {
        // 1. Verify session is active and get queue_id
        let session = queue_session::Entity::find_by_id(session_id)
            .one(db)
            .await?
            .ok_or(AppError::NotFound)?;
            
        if session.status != "active" {
            return Err(AppError::BadRequest("Session is not active".into()));
        }

        // 2. Atomic increment of ticket number (Transaction)
        let txn = db.begin().await?;
        
        let count = queue_ticket::Entity::find()
            .filter(queue_ticket::Column::SessionId.eq(session_id))
            .count(&txn)
            .await?;
            
        let next_number = (count as i32) + 1;
        let now = Utc::now().fixed_offset();

        let new_ticket = queue_ticket::ActiveModel {
            id: Set(Uuid::new_v4()),
            session_id: Set(session_id),
            display_name: Set(display_name.clone()),
            phone_number: Set(phone_number),
            ticket_number: Set(next_number),
            status: Set("waiting".to_owned()),
            joined_at: Set(now),
            created_at: Set(now),
            updated_at: Set(now),
            ..Default::default()
        };

        let result = new_ticket.insert(&txn).await.map_err(|e| e.into())?;
        txn.commit().await?;
        
        // 3. Broadcast Event
        let _ = tx.send(QueueEvent::TicketJoined {
            queue_id: session.queue_id,
            ticket_id: result.id,
            number: result.ticket_number,
            name: display_name,
        });
        
        Ok(result)
    }

    pub async fn call_next(
        db: &DatabaseConnection,
        tx: &broadcast::Sender<QueueEvent>,
        session_id: Uuid,
    ) -> AppResult<queue_ticket::Model> {
        let session = queue_session::Entity::find_by_id(session_id)
            .one(db)
            .await?
            .ok_or(AppError::NotFound)?;

        // Find the earliest waiting ticket
        let next_ticket = queue_ticket::Entity::find()
            .filter(queue_ticket::Column::SessionId.eq(session_id))
            .filter(queue_ticket::Column::Status.eq("waiting"))
            .order_by_asc(queue_ticket::Column::TicketNumber)
            .one(db)
            .await?
            .ok_or_else(|| AppError::BadRequest("No waiting customers".into()))?;

        let mut ticket: queue_ticket::ActiveModel = next_ticket.into();
        let now = Utc::now().fixed_offset();
        
        ticket.status = Set("called".to_owned());
        ticket.called_at = Set(Some(now));
        ticket.updated_at = Set(now);
        
        let result = ticket.update(db).await.map_err(|e| e.into())?;

        // Broadcast Event
        let _ = tx.send(QueueEvent::TicketCalled {
            queue_id: session.queue_id,
            ticket_id: result.id,
            number: result.ticket_number,
        });

        Ok(result)
    }

    pub async fn update_status(
        db: &DatabaseConnection,
        tx: &broadcast::Sender<QueueEvent>,
        ticket_id: Uuid,
        new_status: &str,
    ) -> AppResult<queue_ticket::Model> {
        let ticket = queue_ticket::Entity::find_by_id(ticket_id)
            .one(db)
            .await?
            .ok_or(AppError::NotFound)?;

        let session = queue_session::Entity::find_by_id(ticket.session_id)
            .one(db)
            .await?
            .ok_or(AppError::NotFound)?;

        let mut t_active: queue_ticket::ActiveModel = ticket.into();
        let now = Utc::now().fixed_offset();
        
        match new_status {
            "served" => t_active.served_at = Set(Some(now)),
            "skipped" => t_active.skipped_at = Set(Some(now)),
            _ => {}
        }
        
        t_active.status = Set(new_status.to_owned());
        t_active.updated_at = Set(now);
        
        let result = t_active.update(db).await.map_err(|e| e.into())?;

        // Broadcast Event
        let _ = tx.send(QueueEvent::TicketUpdated {
            queue_id: session.queue_id,
            ticket_id: result.id,
            status: result.status.clone(),
        });

        Ok(result)
    }

    pub async fn get_ticket_status(
        db: &DatabaseConnection,
        ticket_id: Uuid,
    ) -> AppResult<(queue_ticket::Model, i64)> {
        let ticket = queue_ticket::Entity::find_by_id(ticket_id)
            .one(db)
            .await?
            .ok_or(AppError::NotFound)?;

        // Calculate position (how many waiting tickets are ahead of this one)
        let ahead_count = queue_ticket::Entity::find()
            .filter(queue_ticket::Column::SessionId.eq(ticket.session_id))
            .filter(queue_ticket::Column::Status.eq("waiting"))
            .filter(queue_ticket::Column::TicketNumber.lt(ticket.ticket_number))
            .count(db)
            .await?;

        Ok((ticket, ahead_count))
    }
}
