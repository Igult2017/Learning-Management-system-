# Build stage
FROM rust:1.75-slim as builder

WORKDIR /app

# Install dependencies
RUN apt-get update && apt-get install -y \
    pkg-config \
    libssl-dev \
    && rm -rf /var/lib/apt/lists/*

# Copy Cargo files first for caching
COPY Cargo.toml Cargo.lock ./
COPY crates/application/Cargo.toml crates/application/Cargo.toml
COPY crates/domain/Cargo.toml crates/domain/Cargo.toml
COPY crates/api-common/Cargo.toml crates/api-common/Cargo.toml
COPY crates/config/Cargo.toml crates/config/Cargo.toml
COPY crates/infrastructure/Cargo.toml crates/infrastructure/Cargo.toml

# Build dependencies first (caching)
RUN mkdir -p crates/application/src
RUN echo 'fn main() {}' > crates/application/src/main.rs
RUN cargo build --release --bin api 2>&1 | true
RUN rm crates/application/src/main.rs

# Copy source code
COPY crates/application/src ./crates/application/src
COPY crates/domain/src ./crates/domain/src
COPY crates/api-common/src ./crates/api-common/src
COPY crates/config/src ./crates/config/src
COPY crates/infrastructure/src ./crates/infrastructure/src

# Build application
RUN cargo build --release --bin api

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