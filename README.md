# ቴራQ (terraQ) Backend

A high-performance, robust Queue Management System backend built with **Rust**, following **Pure Clean Architecture** principles.

## 🚀 Overview

**ቴራQ** (terraQ) is designed to handle high-concurrency queue operations with real-time updates. The backend is structured to be highly maintainable, testable, and decoupled from external frameworks and databases.

## 🏗️ Architecture: Pure Clean Architecture

The project is organized into four distinct layers to ensure strict separation of concerns:

1.  **Domain Layer** (`src/domain/`): The core of the application. Contains **Entities** (pure data structures) and **Repository Traits** (interfaces). It has zero dependencies on other layers or frameworks.
2.  **Application Layer** (`src/application/`): Contains **Services** that implement business logic. Services use **Dependency Injection (Generics)** to interact with repositories, making them easily testable.
3.  **Infrastructure Layer** (`src/infrastructure/`): The implementation details. Contains **Postgres/SeaORM** repository implementations and external integrations.
4.  **Interface Layer** (`src/interfaces/`): The entry points. Contains **Axum HTTP Handlers**, Middleware, and AppState.

## 🛠️ Technology Stack

*   **Language**: [Rust](https://www.rust-lang.org/) (Edition 2024)
*   **Web Framework**: [Axum](https://github.com/tokio-rs/axum)
*   **Async Runtime**: [Tokio](https://tokio.rs/)
*   **ORM**: [SeaORM](https://www.sea-ql.org/SeaORM/) (PostgreSQL)
*   **Authentication**: [JSON Web Tokens (JWT)](https://jwt.io/) & [Argon2](https://password-hashing.net/argon2/)
*   **Real-time**: [Server-Sent Events (SSE)](https://developer.mozilla.org/en-US/docs/Web/API/Server-sent_events) via Tokio Broadcast

## 🚦 Getting Started

### Prerequisites

*   [Rust](https://rustup.rs/) (latest stable)
*   [Docker](https://www.docker.com/) & [Docker Compose](https://docs.docker.com/compose/)

### Local Setup

1.  **Clone the repository**:
    ```bash
    git clone https://github.com/Keba777/teraq-backend.git
    cd backend
    ```

2.  **Environment Configuration**:
    Copy the `.env.example` to `.env` and adjust the values:
    ```bash
    cp .env.example .env
    ```

3.  **Start the Database**:
    The backend uses Docker for the PostgreSQL database (mapped to port `5437`):
    ```bash
    docker-compose up -d
    ```

4.  **Run the Backend**:
    ```bash
    cargo run
    ```

## 🐳 Docker Deployment

To build and run the entire stack (Database + API) using Docker:

```bash
docker-compose up --build
```

The API will be available at `http://localhost:7000`.

## 📜 Key Features

*   **Multi-Business Support**: Each business can manage multiple queues.
*   **Public Queue Access**: Customers can join queues via a simple public code or link.
*   **Real-time Updates**: Live ticket status updates via SSE.
*   **Clean Separation**: Easily switch databases or frameworks by modifying only the Infrastructure/Interface layers.

## 🛡️ Security

*   Password hashing using **Argon2**.
*   Secure session management via **JWT**.
*   Generic Repository pattern preventing direct DB exposure to business logic.

---
Built with ❤️ by the terraQ Team.
