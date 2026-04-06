use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        // 1. Create Users
        manager
            .create_table(
                Table::create()
                    .table(Users::Table)
                    .if_not_exists()
                    .col(ColumnDef::new(Users::Id).uuid().not_null().primary_key())
                    .col(ColumnDef::new(Users::Email).string().not_null().unique_key())
                    .col(ColumnDef::new(Users::PasswordHash).string().not_null())
                    .col(ColumnDef::new(Users::FullName).string().not_null())
                    .col(ColumnDef::new(Users::Role).string().not_null())
                    .col(ColumnDef::new(Users::CreatedAt).timestamp_with_time_zone().not_null())
                    .col(ColumnDef::new(Users::UpdatedAt).timestamp_with_time_zone().not_null())
                    .to_owned(),
            )
            .await?;

        // 2. Create Businesses
        manager
            .create_table(
                Table::create()
                    .table(Businesses::Table)
                    .if_not_exists()
                    .col(ColumnDef::new(Businesses::Id).uuid().not_null().primary_key())
                    .col(ColumnDef::new(Businesses::OwnerUserId).uuid().not_null())
                    .col(ColumnDef::new(Businesses::Name).string().not_null())
                    .col(ColumnDef::new(Businesses::Slug).string().not_null().unique_key())
                    .col(ColumnDef::new(Businesses::Timezone).string().not_null())
                    .col(ColumnDef::new(Businesses::CreatedAt).timestamp_with_time_zone().not_null())
                    .col(ColumnDef::new(Businesses::UpdatedAt).timestamp_with_time_zone().not_null())
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk-businesses-owner")
                            .from(Businesses::Table, Businesses::OwnerUserId)
                            .to(Users::Table, Users::Id),
                    )
                    .to_owned(),
            )
            .await?;

        // 3. Create Queues
        manager
            .create_table(
                Table::create()
                    .table(Queues::Table)
                    .if_not_exists()
                    .col(ColumnDef::new(Queues::Id).uuid().not_null().primary_key())
                    .col(ColumnDef::new(Queues::BusinessId).uuid().not_null())
                    .col(ColumnDef::new(Queues::Name).string().not_null())
                    .col(ColumnDef::new(Queues::Status).string().not_null())
                    .col(ColumnDef::new(Queues::PublicCode).string().not_null().unique_key())
                    .col(ColumnDef::new(Queues::AllowAnonymousJoin).boolean().not_null().default(true))
                    .col(ColumnDef::new(Queues::CreatedAt).timestamp_with_time_zone().not_null())
                    .col(ColumnDef::new(Queues::UpdatedAt).timestamp_with_time_zone().not_null())
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk-queues-business")
                            .from(Queues::Table, Queues::BusinessId)
                            .to(Businesses::Table, Businesses::Id),
                    )
                    .to_owned(),
            )
            .await?;

        // 4. Create QueueSessions
        manager
            .create_table(
                Table::create()
                    .table(QueueSessions::Table)
                    .if_not_exists()
                    .col(ColumnDef::new(QueueSessions::Id).uuid().not_null().primary_key())
                    .col(ColumnDef::new(QueueSessions::QueueId).uuid().not_null())
                    .col(ColumnDef::new(QueueSessions::StartedByUserId).uuid().not_null())
                    .col(ColumnDef::new(QueueSessions::StartedAt).timestamp_with_time_zone().not_null())
                    .col(ColumnDef::new(QueueSessions::EndedAt).timestamp_with_time_zone())
                    .col(ColumnDef::new(QueueSessions::Status).string().not_null())
                    .col(ColumnDef::new(QueueSessions::CreatedAt).timestamp_with_time_zone().not_null())
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk-sessions-queue")
                            .from(QueueSessions::Table, QueueSessions::QueueId)
                            .to(Queues::Table, Queues::Id),
                    )
                    .to_owned(),
            )
            .await?;

        // 5. Create QueueTickets
        manager
            .create_table(
                Table::create()
                    .table(QueueTickets::Table)
                    .if_not_exists()
                    .col(ColumnDef::new(QueueTickets::Id).uuid().not_null().primary_key())
                    .col(ColumnDef::new(QueueTickets::SessionId).uuid().not_null())
                    .col(ColumnDef::new(QueueTickets::DisplayName).string().not_null())
                    .col(ColumnDef::new(QueueTickets::PhoneNumber).string())
                    .col(ColumnDef::new(QueueTickets::TicketNumber).integer().not_null())
                    .col(ColumnDef::new(QueueTickets::Status).string().not_null())
                    .col(ColumnDef::new(QueueTickets::JoinedAt).timestamp_with_time_zone().not_null())
                    .col(ColumnDef::new(QueueTickets::CalledAt).timestamp_with_time_zone())
                    .col(ColumnDef::new(QueueTickets::ServedAt).timestamp_with_time_zone())
                    .col(ColumnDef::new(QueueTickets::SkippedAt).timestamp_with_time_zone())
                    .col(ColumnDef::new(QueueTickets::CreatedAt).timestamp_with_time_zone().not_null())
                    .col(ColumnDef::new(QueueTickets::UpdatedAt).timestamp_with_time_zone().not_null())
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk-tickets-session")
                            .from(QueueTickets::Table, QueueTickets::SessionId)
                            .to(QueueSessions::Table, QueueSessions::Id),
                    )
                    .to_owned(),
            )
            .await?;

        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager.drop_table(Table::drop().table(QueueTickets::Table).to_owned()).await?;
        manager.drop_table(Table::drop().table(QueueSessions::Table).to_owned()).await?;
        manager.drop_table(Table::drop().table(Queues::Table).to_owned()).await?;
        manager.drop_table(Table::drop().table(Businesses::Table).to_owned()).await?;
        manager.drop_table(Table::drop().table(Users::Table).to_owned()).await?;
        Ok(())
    }
}

#[derive(DeriveIden)]
enum Users {
    Table,
    Id,
    Email,
    PasswordHash,
    FullName,
    Role,
    CreatedAt,
    UpdatedAt,
}

#[derive(DeriveIden)]
enum Businesses {
    Table,
    Id,
    OwnerUserId,
    Name,
    Slug,
    Timezone,
    CreatedAt,
    UpdatedAt,
}

#[derive(DeriveIden)]
enum Queues {
    Table,
    Id,
    BusinessId,
    Name,
    Status,
    PublicCode,
    AllowAnonymousJoin,
    CreatedAt,
    UpdatedAt,
}

#[derive(DeriveIden)]
enum QueueSessions {
    Table,
    Id,
    QueueId,
    StartedByUserId,
    StartedAt,
    EndedAt,
    Status,
    CreatedAt,
}

#[derive(DeriveIden)]
enum QueueTickets {
    Table,
    Id,
    SessionId,
    DisplayName,
    PhoneNumber,
    TicketNumber,
    Status,
    JoinedAt,
    CalledAt,
    ServedAt,
    SkippedAt,
    CreatedAt,
    UpdatedAt,
}
