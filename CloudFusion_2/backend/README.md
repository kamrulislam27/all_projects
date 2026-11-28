# CloudFusion Backend

**Language:** Rust 1.75+  
**Framework:** Axum + Tokio + SQLx (SQLite)  
**Status:** Empty scaffold (ready for scaffolding task)  

---

## Installation & Setup

### Prerequisites
- **Rust toolchain** 1.75 or later (install via rustup: `https://rustup.rs`)
- **SQLite3** command-line tool available on PATH (optional, for migration testing)
- Git initialized in project root

### Install Rust
```powershell
# Official installer (Windows)
Invoke-WebRequest -Uri https://sh.rustup.rs -OutFile rustup-init.exe
.\rustup-init.exe -y --default-toolchain stable

# Verify installation
rustc --version  # Should show 1.75+
cargo --version
```

---

## Project Structure (To Be Created by Task 1)

```
backend/
├── src/
│   ├── main.rs           # Axum server entry point + route assembly
│   ├── config.rs         # Environment variable loading and validation
│   ├── db.rs             # SQLx connection pool setup for SQLite
│   ├── error.rs          # Custom error types and mapping to HTTP responses
│   └── routes/           # API route handlers (per resource)
│       ├── health.rs     # GET /api/v1/health
│       ├── auth.rs       # Authentication endpoints (pending)
│       ├── accounts.rs   # Cloud account management (pending)
│       ├── files.rs      # File operations (pending)
│       └── ...           # Remaining route modules
├── migrations/           # SQLx migration files
│   └── 001_initial_schema.sql  # SQLite schema with 15 tables
├── Cargo.toml            # Crate definition + dependencies
└── .env.example          # Required environment variables template
```

---

## Environment Variables

Required (create `.env` file based on `.env.example`):

| Variable | Purpose | Default/Example | Required |
|----------|---------|-----------------|----------|
| `DATABASE_URL` | SQLite database path | `sqlite:cloudfusion.db` | ✅ Yes |
| `CLOUDFUSION_ENV` | Runtime environment | `development` | ⚠️ No (defaults to dev) |
| `CLOUDFUSION_JWT_SECRET` | JWT signing secret | `<generate-secure-random>` | ✅ Yes for auth |

**Security Note:** Never commit `.env` file to Git. Add to `.gitignore`. Generate secure JWT secret using:
```rust
use uuid::Uuid;
let secret = Uuid::new_v4().to_string(); // Or use `openssl rand -hex 32`
```

---

## Database Setup

### Run Migrations
```bash
# Apply all pending migrations to DATABASE_URL
sqlx migrate run

# Verify schema created
sqlite3 cloudfusion.db ".schema"
```

### Connection Pool (SQLx)
Initial setup enables:
- WAL mode: `PRAGMA journal_mode=WAL;`
- Foreign keys: `PRAGMA foreign_keys=ON;`
- Connection pool size: configurable via env var (default: 5 connections)

---

## Development Workflow

### Build & Run Server
```bash
# Debug build (faster compilation, slower runtime)
cargo run --bin cloudfusion-backend

# Release build (optimized for production)
cargo run --release --bin cloudfusion-backend

# Test health endpoint after server starts
curl http://localhost:3000/api/v1/health
```

### Run Tests
```bash
# Unit tests
cargo test --lib

# Integration tests (requires SQLite database running)
DATABASE_URL=sqlite:test.db cargo test --test integration

# Coverage analysis
cargo tarpaulin --out Html  # Requires cargo-tarpaulin installed
```

### Check Compilation
```bash
# Verify all code compiles without errors (fast, no full build)
cargo check

# Specific crate check
cargo check --package cloudfusion-backend
```

---

## Dependencies (Planned for Task 1)

| Crate | Version | Purpose |
|-------|---------|---------|
| `axum` | 0.8 | Web framework with Tower integration |
| `tokio` | 1 | Async runtime with full features |
| `sqlx` | 0.8 | Database access with compile-time query checking |
| `serde` | 1 | Serialization/deserialization (derive feature) |
| `serde_json` | 1 | JSON support for serde |
| `dotenvy` | 0.15 | Load environment variables from .env files |
| `uuid` | 1 | UUID v4 generation (for tokens, IDs) |
| `chrono` | 0.4 | DateTime handling with serialization |
| `thiserror` | 1 | Error type derivation |

---

## API Endpoint Convention

All endpoints follow RESTful conventions under `/api/v1/`:

```rust
GET    /api/v1/health          # Health check (no auth required)
POST   /api/v1/auth/login      # User login
POST   /api/v1/auth/logout     # End session
GET    /api/v1/accounts        # List cloud accounts (auth required)
POST   /api/v1/accounts        # Create new account (auth required)
# ... more endpoints to be implemented per NEXT_TASKS.md
```

### Response Format
**Success:** HTTP 2xx with JSON body  
**Error:** HTTP 4xx/5xx with consistent error object:
```json
{
  "error": {
    "code": "VALIDATION_ERROR",
    "message": "Invalid input provided",
    "details": {
      "field": ["Specific validation message"]
    }
  }
}
```

---

## Security Considerations

1. **JWT Secret:** Must set `CLOUDFUSION_JWT_SECRET` in production (dev fallback allowed but logged)
2. **Database Path:** Use absolute path in production, relative in development
3. **Error Handling:** Never expose internal errors to clients; log details server-side only
4. **Path Traversal:** Sanitize all file path inputs; enforce per-account root paths
5. **Rate Limiting:** Implement on sensitive endpoints (login, password change)

---

## Notes for New Sessions

- **Task 1 is required first:** Backend scaffolding must complete before any other work
- **Approval workflow:** Per AGENTS.md Section A9, wait for owner approval before implementation
- **Rust toolchain:** Install via rustup if not present; `rustc --version` to verify
- **SQLite mode:** Ensure WAL enabled for concurrency during development

---

*This README is maintained by the memory system. Update when setup procedures or dependencies change.*
