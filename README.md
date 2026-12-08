# VWS Backend

Rust workspace for the VWS backend services and shared libraries.

## Workspace Layout

- `crates/core` — Shared domain logic and utilities (`core`)
- `services/api` — Axum REST API service with PostgreSQL (`sqlx`) and SQL migrations
- `services/api_gateway` — API gateway service (scaffold)
- `services/dns` — DNS service (scaffold)
- `services/runtime_manager` — Runtime manager service (scaffold)

## Prerequisites

- Rust toolchain managed via `rust-toolchain.toml` (`stable` with `rustfmt`, `clippy`, `rust-src`, `rust-analyzer`)
- `clang` and `mold` (configured in `.cargo/config.toml` for `x86_64-unknown-linux-gnu`)
- Docker & Docker Compose (for PostgreSQL, Redis, Kafka, and RabbitMQ)
- Optional: `cargo-deny` (`cargo install --locked cargo-deny`) for dependency/license auditing

## Getting Started

1. Copy environment variables and start local infrastructure:

   ```sh
   cp .env.example .env
   make infra-up
   ```

2. Enable repository Git hooks (runs formatting and Clippy checks before each commit):

   ```sh
   make hooks
   ```

3. Run the full verification suite:

   ```sh
   make ci
   ```

## Developer Commands

Run `make help` to list all targets, or use the Cargo aliases in `.cargo/config.toml`:

- `make fmt` — Format all workspace files (`cargo fmt --all`)
- `make fmt-check` — Verify formatting (`cargo fmt-check`)
- `make lint` — Run Clippy across all targets and features with warnings denied (`cargo lint`)
- `make test` — Run all workspace tests
- `make doc` — Build documentation with warnings denied (`cargo doc-check`)
- `make deny` — Run `cargo deny check` using `deny.toml`
- `make ci` — Run `fmt-check`, `lint`, `test`, and `doc`

## Code Quality Configuration

- **Workspace Lints (`Cargo.toml`)**: Enforces `unsafe_code = "forbid"`, strict Rust/Rustdoc lints (`broken_intra_doc_links = "deny"`), `clippy::all`, `clippy::pedantic`, and production safety lints (`unwrap_used`, `expect_used`, `panic`, `dbg_macro`, `todo`).
- **Formatting (`rustfmt.toml`, `.editorconfig`, `.gitattributes`)**: Rust 2024 style edition, 100-column max width, LF line endings, and consistent indentation across TOML/YAML/SQL/Makefile.
- **CI (`.github/workflows/ci.yml`)**: Runs format, Clippy, tests, docs, `cargo-deny`, and `docker compose config` validation on pushes and pull requests to `main`.
