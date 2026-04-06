pub mod user;
pub mod business;
pub mod queue;
pub mod queue_session;
pub mod queue_ticket;

pub use user::Entity as User;
pub use business::Entity as Business;
pub use queue::Entity as Queue;
pub use queue_session::Entity as QueueSession;
pub use queue_ticket::Entity as QueueTicket;
