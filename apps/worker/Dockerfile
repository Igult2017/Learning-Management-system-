# Build stage
FROM rust:1.75-slim as builder

WORKDIR /app

# Install dependencies
RUN apt-get update && apt-get install -y \
    pkg-config \
    libssl-dev \
    && rm -rf /var/lib/apt/lists/*

# Copy workspace Cargo.toml and Cargo.lock
COPY ../../Cargo.toml ../../Cargo.lock ./
COPY ../../crates ./crates

# Build dependencies
RUN mkdir -p src && echo "fn main() {}" > src/main.rs
RUN cargo build --release --bin worker
RUN rm src/main.rs

# Copy source code
COPY src ./src
COPY ../../crates ./crates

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