# CloudFusion Agents Rules

## Core Rules
- **No implementation without authorization.**
- **Phase-gated development.**
- **Documentation-first approach.**
- **No destructive actions.**
- **Security-first engineering.**
- **No Docker Desktop — use Kiri.**

## Architecture Boundaries
- Multi-tenant SaaS (Personal + Organizations).
- Unified virtual drive (WinFsp).
- User-controlled execution (Local vs Cloud).
- On-demand caching.

## Coding Standards
- Rust (Tokio, Axum, SQLx).
- PostgreSQL.
- React/TypeScript.

## Security
- No secrets in Git.
- Authenticated encryption for credentials.
- Centralized authorization.

## Testing
- Automated testing mandatory for all components.

## Kiri Runtime Rules
- Kiri is the ONLY container runtime.
- Verify all Kiri commands before use.
- No undocumented fallback to Docker.
