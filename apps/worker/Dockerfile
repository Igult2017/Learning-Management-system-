# Build stage
FROM rust:1.75-slim as builder

WORKDIR /app

# Install dependencies
RUN apt-get update && apt-get install -y \
    pkg-config \
    libssl-dev \
    && rm -rf /var/lib/apt/lists/*

# Copy Cargo.toml and Cargo.lock
COPY Cargo.toml Cargo.lock ./
COPY crates/ ./crates/
COPY apps/worker/Cargo.toml ./apps/worker/

# Build dependencies
RUN mkdir -p apps/worker/src && echo "fn main() {}" > apps/worker/src/main.rs
RUN cargo build --release --bin worker
RUN rm apps/worker/src/main.rs

# Copy source code
COPY apps/worker/src ./apps/worker/src
COPY crates/ ./crates/

# Build application
RUN cargo build --release --bin worker

# Runtime stage
FROM debian:bookworm-slim

RUN apt-get update && apt-get install -y \
    ca-certificates \
    libssl3 \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app

COPY --from=builder /app/target/release/worker .

CMD ["./worker"]