use crate::domain::entities::{QueueTicket, QueueSession};
use crate::domain::repositories::{TicketRepository, QueueRepository};
use crate::error::{AppError, AppResult};
use crate::application::events::QueueEvent;
use uuid::Uuid;
use chrono::Utc;
use tokio::sync::broadcast;
use std::sync::Arc;

pub struct TicketService<TR: TicketRepository, QR: QueueRepository> {
    ticket_repo: Arc<TR>,
    queue_repo: Arc<QR>,
}

impl<TR: TicketRepository, QR: QueueRepository> TicketService<TR, QR> {
    pub fn new(
        ticket_repo: Arc<TR>,
        queue_repo: Arc<QR>,
    ) -> Self {
        Self { ticket_repo, queue_repo }
    }

    pub async fn join(
        &self,
        tx: &broadcast::Sender<QueueEvent>,
        session_id: Uuid,
        display_name: String,
        phone_number: Option<String>,
    ) -> AppResult<QueueTicket> {
        let session = self.queue_repo.find_session_by_id(session_id)
            .await?
            .ok_or(AppError::NotFound)?;
            
        if session.status != "active" {
            return Err(AppError::BadRequest("Session is not active".into()));
        }

        let last_number = self.ticket_repo.get_last_ticket_number(session_id).await?;
        let next_number = last_number + 1;
        let now = Utc::now();

        let ticket = QueueTicket {
            id: Uuid::new_v4(),
            session_id,
            display_name: display_name.clone(),
            phone_number,
            ticket_number: next_number,
            status: "waiting".to_owned(),
            joined_at: now,
            called_at: None,
            served_at: None,
            skipped_at: None,
            created_at: now,
            updated_at: now,
        };

        let result = self.ticket_repo.create(ticket).await?;
        
        let _ = tx.send(QueueEvent::TicketJoined {
            queue_id: session.queue_id,
            ticket_id: result.id,
            number: result.ticket_number,
            name: display_name,
        });
        
        Ok(result)
    }

    pub async fn call_next(
        &self,
        tx: &broadcast::Sender<QueueEvent>,
        session_id: Uuid,
    ) -> AppResult<QueueTicket> {
        let session = self.queue_repo.find_session_by_id(session_id)
            .await?
            .ok_or(AppError::NotFound)?;

        let mut ticket = self.ticket_repo.find_next_waiting_ticket_by_session(session_id)
            .await?
            .ok_or_else(|| AppError::BadRequest("No waiting customers".into()))?;

        let now = Utc::now();
        ticket.status = "called".to_owned();
        ticket.called_at = Some(now);
        ticket.updated_at = now;
        
        let result = self.ticket_repo.update(ticket).await?;

        let _ = tx.send(QueueEvent::TicketCalled {
            queue_id: session.queue_id,
            ticket_id: result.id,
            number: result.ticket_number,
        });

        Ok(result)
    }

    pub async fn update_status(
        &self,
        tx: &broadcast::Sender<QueueEvent>,
        ticket_id: Uuid,
        new_status: &str,
    ) -> AppResult<QueueTicket> {
        let mut ticket = self.ticket_repo.find_by_id(ticket_id)
            .await?
            .ok_or(AppError::NotFound)?;

        let session = self.queue_repo.find_session_by_id(ticket.session_id)
            .await?
            .ok_or(AppError::NotFound)?;

        let now = Utc::now();
        
        match new_status {
            "served" => ticket.served_at = Some(now),
            "skipped" => ticket.skipped_at = Some(now),
            _ => {}
        }
        
        ticket.status = new_status.to_owned();
        ticket.updated_at = now;
        
        let result = self.ticket_repo.update(ticket).await?;

        let _ = tx.send(QueueEvent::TicketUpdated {
            queue_id: session.queue_id,
            ticket_id: result.id,
            status: result.status.clone(),
        });

        Ok(result)
    }

    pub async fn get_ticket_status(
        &self,
        ticket_id: Uuid,
    ) -> AppResult<(QueueTicket, i64)> {
        let ticket = self.ticket_repo.find_by_id(ticket_id)
            .await?
            .ok_or(AppError::NotFound)?;

        let active_tickets = self.ticket_repo.find_active_tickets_by_session(ticket.session_id).await?;
        let ahead_count = active_tickets.iter()
            .filter(|t| t.status == "waiting" && t.ticket_number < ticket.ticket_number)
            .count() as i64;

        Ok((ticket, ahead_count))
    }
}
