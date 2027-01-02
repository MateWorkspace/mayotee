# Mayotee Backend

Mayotee's authentication, identity, and authorization backend. It is a Rust (edition
2024) service built on Axum, SQLx, and PostgreSQL.

It provides:

- Username/password sign-in with username or verified email, JWT access/refresh
  sessions, and long-lived `may-` API keys.
- Roles and permission-based authorization resolved live from the database.
- Profile management, password changes, avatar uploads, email verification, and
  password reset via OTP.
- Admin APIs for users, roles, permission grants, and API keys.
- Optional Redis caching, S3-compatible avatar storage, and SMTP email delivery.

All HTTP routes live under `/v1`; the OpenAPI document is served at
`/v1/openapi.json` and build metadata at `/v1/version`. The service also serves a gRPC
API (always enabled alongside HTTP) from the protobuf contract package under
`proto/`. Generated Rust and TypeScript clients/messages are committed under
`proto/gen/{rust,ts}`; `proto/` is both a Rust crate (`mayotee-proto`) consumed by the
backend and a private Node.js package (`@mayotee/proto`).

## Deployment

### Requirements

- Rust toolchain with edition 2024 support for local/native runs.
- PostgreSQL. Migrations in `database/migrations/` are applied automatically at
  startup.
- Optional: Redis (when `MAYOTEE_BE_CACHE_BACKEND=redis`), S3-compatible object storage
  (avatars), and SMTP relay(s) (verification/reset emails).

### Configuration

Copy `.env.example` to `.env` and set the values for your environment:

```bash
cd backend
cp .env.example .env
```

Key settings:

- **PostgreSQL:** `MAYOTEE_BE_POSTGRES_*`. Set
  `MAYOTEE_BE_POSTGRES_CREATE_DATABASE=true` if the service should create the database
  on startup (`false` is safer for managed deployments).
- **Auth:** `MAYOTEE_BE_AUTH_ACCESS_SECRET` must be a strong secret; adjust token TTLs
  and bcrypt cost as needed.
- **Cache:** `MAYOTEE_BE_CACHE_BACKEND=moka` (default, in-process) or `redis` with
  `MAYOTEE_BE_REDIS_URL`, optional `MAYOTEE_BE_REDIS_PASSWORD`, `MAYOTEE_BE_REDIS_DATABASE`,
  and `MAYOTEE_BE_CACHE_NAMESPACE`.
- **Optional capabilities:** leave `MAYOTEE_BE_S3_URI` empty to disable avatar storage
  and leave SMTP server values empty to disable email delivery. When SMTP is
  configured, `MAYOTEE_BE_EMAIL_VERIF_OTP_SECRET` is required.
- **HTTP/gRPC:** `MAYOTEE_BE_HTTP_ADDR` (default `0.0.0.0:8080`),
  `MAYOTEE_BE_GRPC_ADDR` (default `0.0.0.0:9090`, always enabled),
  `MAYOTEE_BE_HTTP_CORS_ORIGINS`, and `MAYOTEE_BE_PUBLIC_API_BASE_URL`.

The migration `000003_seed_default_accounts` creates two bootstrap accounts:

- `admin` — display name `Default Admin`, role `Administrator` with every
  permission in the catalog.
- `user` — display name `Default User`, default role `User` with no
  administrative permissions.

Only bcrypt hashes are stored for these accounts. The initial passwords are issued
separately and are not committed to the repository; change them after first sign-in.

### Run locally

```bash
cd backend
cargo run --release
```

The service applies migrations, binds the configured address, and shuts down
gracefully on Ctrl-C/SIGTERM.

### Run with Docker Compose

The image is built by `Dockerfile` (multi-stage Rust build, slim Debian runtime,
non-root user `mayotee`, binary at `/usr/local/bin/mayotee-backend`).

```bash
# From the repository root
docker compose -f backend/docker-compose.yaml up --build -d
```

Compose builds from the repository root because the backend depends on the `proto/`
crate. It reads `backend/.env` and configures:

- `DOCKER_COMPOSE_CONTAINER_NAME` (default `mayotee-backend`)
- `DOCKER_COMPOSE_HOST_PORT` (default `12501`, mapped to container port `8080`)
- `DOCKER_COMPOSE_GRPC_HOST_PORT` (default `12502`, mapped to container port `9090`)

It joins the shared external Docker network `mate-net`, and host services are addressed through the machine name `dodol.local`. Useful commands:

```bash
docker compose -f backend/docker-compose.yaml logs -f
docker compose -f backend/docker-compose.yaml down
```

Validate the effective Compose configuration with:

```bash
docker compose -f backend/docker-compose.yaml config
```

### Proto generation

```bash
make -C proto lint
make -C proto generate
cargo check --manifest-path proto/Cargo.toml
pnpm --dir proto install --frozen-lockfile
pnpm --dir proto build
```

## Testing

Run formatting and compile checks first:

```bash
cd backend
cargo fmt --check
cargo check --all-targets
```

### Unit tests

Unit tests use mocks and require no external services:

```bash
cargo test --test unit
```

They cover config parsing, domain contracts/models, infrastructure adapters,
application usecases, and presentation handlers/middleware. Reusable mocks live in
`tests/mock/` and mirror `src/`; unit tests live in `tests/unit/`.

### Integration tests

Integration tests use real PostgreSQL and Redis and load only
`backend/.env.integration` (process environment variables are ignored):

```bash
cd backend
cargo test --test integration
```

Create `.env.integration` (it is gitignored) starting from `.env.example` and adjust
it for test resources:

- PostgreSQL database name **must end with `_test`** (for example `mayotee_test`)
  and `MAYOTEE_BE_POSTGRES_CREATE_DATABASE` must be `false`.
- `MAYOTEE_BE_CACHE_NAMESPACE` must end in `_test` at its root (for example
  `mayotee_test:v1`), and `MAYOTEE_BE_CACHE_BACKEND` should be `redis` for cache tests.
- Redis connection uses the configured URL, password, and logical database.
- If S3 settings are present, use a bucket such as `mayotee-test` and `_test`
  prefixes such as `avatars_test`; S3 bucket names reject underscores.
- SMTP/S3 are cleared by the integration harness for core flow tests, which capture
  mail and avatar storage rather than touching external services.

The harness applies migrations, serializes database tests, truncates domain tables
between tests, and clears only keys under the configured cache namespace (never
`FLUSHDB`). gRPC integration tests start a real server over a loopback port with the
generated tonic clients and the same capture adapters. Keep `.env.integration` secrets
private. Run the full suite, including
library tests, with:

```bash
cargo test
```
