# Stage 1: Build the backend binary
FROM rust:1.80-slim-bullseye AS builder

WORKDIR /app

# Install dependencies for building
RUN apt-get update && apt-get install -y \
    pkg-config \
    libssl-dev \
    && rm -rf /var/lib/apt/lists/*

# Copy configuration and source files
COPY Cargo.toml ./
# Create dummy main.rs to cache dependencies
RUN mkdir src && echo "fn main() {}" > src/main.rs
RUN cargo build --release
RUN rm -rf src

# Now copy the actual source
COPY src ./src
# Touch main.rs to force a rebuild with the actual source
RUN touch src/main.rs
RUN cargo build --release

# Stage 2: Create a minimal runtime image
FROM debian:bullseye-slim

WORKDIR /app

# Install runtime dependencies (SSL)
RUN apt-get update && apt-get install -y \
    ca-certificates \
    libssl1.1 \
    && rm -rf /var/lib/apt/lists/*

# Copy the binary from the builder stage
COPY --from=builder /app/target/release/backend /app/teraq-backend
COPY .env.example /app/.env.example

# Expose the application port
EXPOSE 7000

# Run the backend
CMD ["./teraq-backend"]
