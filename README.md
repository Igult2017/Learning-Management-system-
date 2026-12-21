# College Learning Management System (LMS)

A comprehensive, secure, high-performance Learning Management System for a single college.

## Architecture

- **Frontend**: Next.js 14 + TypeScript + Tailwind CSS + shadcn/ui
- **Backend**: Rust + Axum + Tokio + SQLx + PostgreSQL
- **Database**: PostgreSQL with SQLx migrations
- **Caching**: Redis
- **File Storage**: S3-compatible (Cloudflare R2 / MinIO)
- **Background Jobs**: Separate Rust worker
- **Architecture**: Modular Monolith
- **Deployment**: Docker + Docker Compose

## Project Structure

```
college-lms/
├── apps/
│   ├── web/                 # Next.js frontend
│   ├── api/                 # Rust Axum API server
│   └── worker/              # Rust background worker
├── crates/
│   ├── domain/              # Core business entities, value objects, domain events
│   ├── application/         # Use cases, commands, queries, services
│   ├── infrastructure/      # PostgreSQL repos, Redis, storage, email, messaging
│   ├── api-common/          # Shared API utilities
│   ├── config/              # Configuration management
│   └── test-utils/          # Testing utilities
├── packages/
│   ├── api-client/          # Generated TypeScript API client
│   ├── shared-types/        # Shared TypeScript types
│   ├── validation-schemas/  # Zod validation schemas
│   ├── ui/                  # Shared UI components
│   ├── eslint-config/
│   └── typescript-config/
├── database/
│   ├── migrations/          # SQLx migrations
│   ├── seeds/               # Seed data
│   ├── factories/           # Test factories
│   ├── diagrams/            # ERD diagrams
│   └── queries/             # SQL queries
├── infrastructure/
│   ├── docker/
│   ├── nginx/
│   ├── postgres/
│   ├── redis/
│   ├── monitoring/
│   └── scripts/
├── tests/
│   ├── integration/
│   ├── e2e/
│   ├── load/
│   ├── security/
│   └── fixtures/
├── docs/
├── scripts/
└── .github/workflows/
```

## Getting Started

### Prerequisites

- Rust 1.75+
- Node.js 20+
- pnpm 9+
- Docker & Docker Compose
- PostgreSQL 16+
- Redis 7+

### Development Setup

```bash
# Clone and enter project
cd college-lms

# Start infrastructure
docker-compose -f infrastructure/docker/docker-compose.yml up -d

# Install frontend dependencies
cd apps/web && pnpm install

# Run database migrations
cd ../api && cargo sqlx migrate run

# Start development servers
# Terminal 1: Frontend
cd apps/web && pnpm dev

# Terminal 2: Backend API
cd apps/api && cargo run

# Terminal 3: Background worker
cd apps/worker && cargo run
```

## Environment Variables

Copy `.env.example` to `.env` and configure:

```bash
cp .env.example .env
```

### Key Variables

```env
# Database
DATABASE_URL=postgres://postgres:postgres@localhost:5432/college_lms
REDIS_URL=redis://localhost:6379

# JWT
JWT_SECRET=your-super-secret-jwt-key-change-in-production
JWT_EXPIRATION=86400

# File Storage (S3-compatible)
S3_ENDPOINT=http://localhost:9000
S3_ACCESS_KEY=minioadmin
S3_SECRET_KEY=minioadmin
S3_BUCKET=college-lms
S3_REGION=us-east-1

# Email (optional)
SMTP_HOST=smtp.example.com
SMTP_PORT=587
SMTP_USER=noreply@college.edu
SMTP_PASS=your-smtp-password

# Application
APP_ENV=development
APP_URL=http://localhost:3000
API_URL=http://localhost:8000
```

## Testing

```bash
# Backend tests
cargo test --workspace

# Frontend tests
cd apps/web && pnpm test

# E2E tests
cd apps/web && pnpm test:e2e

# Load tests
k6 run tests/load/examination-load.js
```

## CI/CD Pipeline

The project uses GitHub Actions for continuous integration and deployment:

- **Format Check**: `cargo fmt --check`
- **Clippy Lint**: `cargo clippy -D warnings`
- **Compilation Check**: `cargo check --all-targets`
- **Unit Tests**: `cargo test --all --lib`
- **Doc Tests**: `cargo test --all --doc`
- **Build Release**: `cargo build --release`
- **Docker Build**: Multi-stage Docker builds pushed to registry
- **Security Audit**: `cargo audit`
- **Dependency Check**: `cargo outdated`

Pipeline stages:
1. **PR Checks**: fmt, clippy, check, test
2. **Build**: Release build + artifact upload
3. **Docker**: Build & push on master push
4. **Deploy Staging**: Auto-deploy on master
5. **Deploy Production**: Manual approval after staging

### Running Locally

```bash
# Run all checks locally
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo check --all-targets --all-features
cargo test --workspace --lib
```

## Code Quality

- **Rust Edition**: 2021
- **Minimum Rust Version**: 1.75
- **Formatting**: rustfmt (enforced in CI)
- **Linting**: clippy with pedantic warnings
- **Documentation**: All public APIs must have docs

## API Documentation

When the backend is running, visit:
- Swagger UI: http://localhost:8000/swagger-ui
- OpenAPI JSON: http://localhost:8000/api/openapi.json

## Deployment

```bash
# Build production images
docker-compose -f infrastructure/docker/docker-compose.prod.yml build

# Deploy
docker-compose -f infrastructure/docker/docker-compose.prod.yml up -d
```

## License

MIT License - see LICENSE file for details.