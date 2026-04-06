use crate::domain::entities::{Queue, QueueSession};
use crate::domain::repositories::QueueRepository;
use crate::error::{AppError, AppResult};
use crate::application::events::QueueEvent;
use uuid::Uuid;
use chrono::Utc;
use rand::{distributions::Alphanumeric, Rng};
use tokio::sync::broadcast;
use std::sync::Arc;

pub struct QueueService<R: QueueRepository> {
    repo: Arc<R>,
}

impl<R: QueueRepository> QueueService<R> {
    pub fn new(repo: Arc<R>) -> Self {
        Self { repo }
    }

    pub async fn create(
        &self,
        business_id: Uuid,
        name: String,
    ) -> AppResult<Queue> {
        let public_code: String = rand::thread_rng()
            .sample_iter(&Alphanumeric)
            .take(8)
            .map(char::from)
            .collect();
            
        let now = Utc::now();
        let queue = Queue {
            id: Uuid::new_v4(),
            business_id,
            name,
            status: "active".to_owned(),
            public_code,
            allow_anonymous_join: true,
            created_at: now,
            updated_at: now,
        };

        self.repo.create(queue).await
    }

    pub async fn get_by_business(&self, business_id: Uuid) -> AppResult<Vec<Queue>> {
        self.repo.find_by_business(business_id).await
    }

    pub async fn get_by_id(&self, id: Uuid) -> AppResult<Queue> {
        self.repo.find_by_id(id)
            .await?
            .ok_or(AppError::NotFound)
    }

    pub async fn get_by_public_code(&self, code: &str) -> AppResult<Queue> {
        self.repo.find_by_public_code(code)
            .await?
            .ok_or(AppError::NotFound)
    }

    pub async fn start_session(
        &self,
        tx: &broadcast::Sender<QueueEvent>,
        queue_id: Uuid,
        user_id: Uuid,
    ) -> AppResult<QueueSession> {
        let existing = self.repo.find_active_session(queue_id).await?;
        if existing.is_some() {
            return Err(AppError::BadRequest("A session is already active for this queue".into()));
        }

        let now = Utc::now();
        let session = QueueSession {
            id: Uuid::new_v4(),
            queue_id,
            started_by_user_id: user_id,
            started_at: now,
            ended_at: None,
            status: "active".to_owned(),
            created_at: now,
        };

        let result = self.repo.create_session(session).await?;

        let _ = tx.send(QueueEvent::SessionStarted {
            queue_id,
            session_id: result.id,
        });

        Ok(result)
    }

    pub async fn get_active_session(&self, queue_id: Uuid) -> AppResult<Option<QueueSession>> {
        self.repo.find_active_session(queue_id).await
    }

    pub async fn update_status(&self, queue_id: Uuid, status: &str) -> AppResult<Queue> {
        let mut queue = self.get_by_id(queue_id).await?;
        queue.status = status.to_owned();
        queue.updated_at = Utc::now();
        
        self.repo.update(queue).await
    }
}
