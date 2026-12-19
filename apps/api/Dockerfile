# Build stage
FROM rust:1.75-slim as builder

WORKDIR /app

# Install dependencies
RUN apt-get update && apt-get install -y \
    pkg-config \
    libssl-dev \
    && rm -rf /var/lib/apt/lists/*

# Copy workspace files
COPY Cargo.toml Cargo.lock ./
COPY crates/ ./crates/
COPY apps/api/Cargo.toml ./apps/api/

# Build dependencies
RUN mkdir -p apps/api/src && echo "fn main() {}" > apps/api/src/main.rs
RUN cargo build --release --bin api 2>&1 | tail -20
RUN rm apps/api/src/main.rs

# Copy source code
COPY apps/api/src ./apps/api/src
COPY crates/ ./crates/

# Build application
RUN cargo build --release --bin api 2>&1 | tail -20

# Runtime stage
FROM debian:bookworm-slim

RUN apt-get update && apt-get install -y \
    ca-certificates \
    libssl3 \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app

COPY --from=builder /app/target/release/api .

EXPOSE 8000

CMD ["./api"]