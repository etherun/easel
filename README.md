# Easel

A high-performance user authentication microservice built with Rust. Originally rewritten from a Python/FastAPI backend, Easel serves as the identity layer providing session-based authentication with Redis-backed sessions.

## Tech Stack

| Layer | Technology | Purpose |
|-------|-----------|---------|
| **Web Framework** | [axum 0.8](https://github.com/tokio-rs/axum) | Async web framework with type-safe extractors |
| **Async Runtime** | [tokio](https://tokio.rs) | Async I/O runtime |
| **ORM** | [sea-orm 1.1](https://www.sea-ql.org/SeaORM/) | Async ORM with compile-time query safety |
| **Cache** | [redis-rs 0.27](https://github.com/redis-rs/redis-rs) | Redis client with Lua scripting support |
| **Config** | TOML + env vars + [Nacos](https://nacos.io) | Hybrid configuration management |
| **Validation** | [validator](https://github.com/Keats/validator) | Input validation with derive macros |
| **Logging** | [tracing](https://github.com/tokio-rs/tracing) | Structured, async-aware logging |
| **HTTP Client** | [reqwest](https://github.com/seanmonstar/reqwest) | Async HTTP client for Nacos and external calls |

## Project Structure

```
src/
├── main.rs                 # Entry point: config, DB, Redis, middleware, server
├── lib.rs                  # Module declarations + AppState definition
│
├── config/                 # Configuration management
│   ├── mod.rs              # Settings struct + TOML/env loading
│   └── nacos.rs            # Nacos HTTP config fetcher
│
├── core/                   # Shared types
│   ├── error.rs            # AppError enum + AppErrorKind + IntoResponse
│   └── response.rs         # ApiResponse wrapper
│
├── database/               # Database layer
│   ├── mod.rs              # Connection setup
│   └── entity/
│       └── user.rs         # User entity (sea-orm model)
│
├── migration/              # Database migrations (sea-orm-migration)
│   └── m20240101_*.rs      # Create users table
│
├── redis/                  # Redis layer
│   ├── mod.rs              # Connection setup
│   └── session.rs          # Session manager + Lua scripts
│
├── middleware/             # Request middleware
│   ├── session.rs          # Session cookie management
│   └── logging.rs          # Request/response logging
│
├── extractors/             # Custom axum extractors
│   └── auth.rs             # AuthUser, OptionalAuthUser, AdminUser
│
├── utils/                  # Utilities
│   ├── crypto.rs           # Password hashing + session ID generation
│   ├── http.rs             # HTTP client wrapper
│   ├── file.rs             # File cache utilities
│   └── validators.rs       # Email/phone validation
│
└── views/                  # Route handlers
    ├── mod.rs              # Root router + /ping
    └── users/
        ├── handler.rs      # register, login, current-user, logout
        ├── schema.rs       # Request/response schemas
        └── service.rs      # User business logic

config/
├── default.toml            # Base configuration
├── dev.toml                # Development overrides
└── prod.toml               # Production overrides
```

## Prerequisites

- **Rust** 1.96+ (2024 edition)
- **MySQL** 8.0+
- **Redis** 6.0+

## Quick Start

### 1. Clone and configure

```bash
git clone <repo-url>
cd Easel
cp config/default.toml config/dev.toml   # if not already present
```

Edit `config/dev.toml` with your local MySQL and Redis connection details.

### 2. Set environment

```bash
export ENV=dev
# Optional: override sensitive values
export NACOS_ACCESS_KEY=your_key
export NACOS_SECRET_KEY=your_secret
```

### 3. Build and run

```bash
cargo build
cargo run
```

The server starts on `0.0.0.0:8080` by default. Override with `PORT=3000 cargo run`.

### 4. Test

```bash
# Health check
curl http://localhost:8080/api/v1/ping

# Register
curl -X POST http://localhost:8080/api/v1/register \
  -H "Content-Type: application/json" \
  -d '{"username": "testuser", "password": "securepass123"}'

# Login (returns Set-Cookie header)
curl -v -X POST http://localhost:8080/api/v1/login \
  -H "Content-Type: application/json" \
  -d '{"username": "testuser", "password": "securepass123"}' \
  -c cookies.txt

# Get current user (requires session cookie)
curl http://localhost:8080/api/v1/current-user -b cookies.txt

# Logout
curl -X POST http://localhost:8080/api/v1/logout -b cookies.txt
```

## API Endpoints

All routes are prefixed with `/api/v1`.

| Method | Path | Auth | Description |
|--------|------|------|-------------|
| `GET` | `/ping` | None | Health check |
| `POST` | `/register` | None | Create user account |
| `POST` | `/login` | None | Authenticate, creates session cookie |
| `GET` | `/current-user` | Session | Get current authenticated user |
| `POST` | `/logout` | Session | Clear session, deletes cookie |

### Request/Response Format

All responses follow a consistent envelope:

```json
{
  "status": "success",
  "data": { ... }
}
```

Error responses:

```json
{
  "status": "INVALID_PASSWORD",
  "data": null
}
```

### Request Schemas

**Register / Login:**
```json
{
  "username": "string (3-50 chars)",
  "password": "string (8-128 chars)"
}
```

## Configuration

### Hybrid Config System

Configuration is loaded in this order (later sources override earlier ones):

1. `config/default.toml` — base defaults
2. `config/{ENV}.toml` — environment-specific overrides
3. Environment variables — `NACOS_ACCESS_KEY`, `NACOS_SECRET_KEY`
4. **Nacos** (optional) — remote config from Alibaba Cloud MSE

### Config File Example

```toml
[server]
allowed_origins = ["http://localhost:3000"]

[db]
host = "127.0.0.1"
port = 3306
user = "root"
password = ""
database = "easel"
pool_size = 10

[redis]
host = "127.0.0.1"
port = 6379
session_db_num = 0

[session]
name = "session_id"
expire_seconds = 3600

[nacos]
enabled = false
```

## Architecture

### Session Management

Sessions are stored in Redis as hashes with atomic Lua scripts:

- **Read + sliding TTL refresh** — `HGETALL` + `EXPIRE` in one atomic operation
- **Write + TTL set** — `HMSET` + `EXPIRE` in one atomic operation

The session middleware:
1. Extracts or generates a session ID (32-byte cryptographically secure random)
2. Creates a `Session` object with a write buffer
3. Inserts it into request extensions for handlers to access
4. After the handler, flushes buffered writes to Redis and sets the cookie

### Middleware Stack

```
Request → Logging → Session → CORS → Handler → CORS → Session (flush) → Logging
```

### Auth Extractors

Three axum extractors replace Python's `Depends(SessionChecker(...))`:

- **`AuthUser`** — requires valid session, returns `uid` + `username`
- **`OptionalAuthUser`** — returns `None` if no session (no error)
- **`AdminUser`** — requires valid session with `is_admin=1`

### Error Handling

Typed `AppErrorKind` enum with automatic HTTP status mapping:

| Kind | Status | String |
|------|--------|--------|
| `InvalidSession` | 403 | `INVALID_SESSION` |
| `InvalidPassword` | 403 | `INVALID_PASSWORD` |
| `UserNotFound` | 403 | `USER_USER_NOTFOUND` |
| `UserIdNotFound` | 403 | `USER_ID_NOTFOUND` |
| `DuplicateAccount` | 403 | `FORBIDDEN_ERROR` |
| `UserNotAdmin` | 403 | `USER_NOT_ADMIN` |
| `ValidationError` | 400 | `VALIDATION_ERROR` |

## Development

### Build

```bash
cargo build              # debug build
cargo build --release    # optimized release build
```

### Lint

```bash
cargo clippy --all-targets
```

### Test

```bash
cargo test
```

### Database Migrations

Migrations run automatically on startup via `sea-orm-migration`. The `users` table is created if it doesn't exist.

## Docker

```dockerfile
FROM rust:1.96-slim AS builder
WORKDIR /app
COPY . .
RUN cargo build --release

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y ca-certificates && rm -rf /var/lib/apt/lists/*
COPY --from=builder /app/target/release/easel /usr/local/bin/easel
COPY config/ /app/config/
WORKDIR /app
ENV ENV=prod
EXPOSE 8080
CMD ["easel"]
```

## Backward Compatibility

This Rust implementation is designed to be a drop-in replacement for the original Python/FastAPI backend:

- **Same API paths and response format**
- **Same session cookie mechanism** (httponly, SameSite=Strict)
- **Same password hashing** (MD5 with salt) for existing user records
- **Same Redis session storage** with identical Lua scripts

> **Note:** Password hashing uses MD5 for backward compatibility with existing user records. New deployments should consider migrating to Argon2.

## License

Private — All rights reserved.
