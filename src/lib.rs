pub mod domain;
pub mod entity;
pub mod migrator;
pub mod application;
pub mod infrastructure;
pub mod interfaces;
pub mod config;
pub mod error;
pub mod utils;

use sea_orm::{Database, DatabaseConnection, DbErr};
use crate::migrator::Migrator;
use sea_orm_migration::prelude::*;

pub async fn setup_database(database_url: &str) -> Result<DatabaseConnection, DbErr> {
    let db = Database::connect(database_url).await?;
    
    // Run migrations on startup
    Migrator::up(&db, None).await.map_err(|e| {
        eprintln!("Migration failed: {:?}", e);
        DbErr::Custom("Migration failed".to_owned())
    })?;
    
    Ok(db)
}
