# WARP.md

This file provides guidance to WARP (warp.dev) when working with code in this repository.

## Common commands

- Build: `cargo build`
- Format: `cargo fmt --all`
- Lint: `cargo clippy --all-targets --all-features -- -D warnings`
- Run locally (Shuttle runtime + Postgres): `cargo shuttle run`
- Run with logs: `RUST_LOG=info cargo shuttle run`
- Tests (all): `cargo test`
- Test by name: `cargo test <test_name_substring>`

Notes
- Database migrations run automatically at startup via `sqlx::migrate!()`.

## Project architecture

- Runtime and framework
  - Actix Web application bootstrapped by Shuttle (`shuttle_runtime`, `shuttle-actix-web`).
  - Postgres connection is injected by Shuttle (`#[shuttle_shared_db::Postgres]`) and passed into the web app state.
- Entry point
  - `src/main.rs`: defines the Actix app, DB pool setup, and mounts routes. Currently exposes a sample `todos` scope with `GET /todos/{id}` and `POST /todos` demonstrating DB access via `sqlx`.
- Domain modules (work-in-progress)
  - `src/product/`: domain for products
    - `api/`: HTTP layer (currently empty stubs)
    - `repository/`: DB access (e.g., `product_repo.rs`) consuming `sqlx::PgPool`
    - `structs/`: core types and DTOs (`product.rs`, `product_new.rs`, `dto/*`, `category.rs`)
  - `src/cart/`: domain for carts
    - `api/`, `repository/`, `structs/` present as scaffolding
  - `src/user/`: domain for users
    - `api/`, `repository/`, `structs/` present as scaffolding
- Persistence
  - SQL migrations in `migrations/`. Current schema defines `products`, `product_sizes`, `product_images` tables.

## Running locally

- Preferred: `cargo shuttle run` (starts the service and provisions a local Postgres compatible with Shuttle’s shared DB integration). Migrations in `migrations/` are applied on boot.
- Service mounts `todos` routes under `/todos`:
  - Create: `POST /todos` with body `{ "note": "..." }`
  - Retrieve: `GET /todos/{id}`

## Migrations and database

- Migrations live in `migrations/` and are executed on startup by `sqlx::migrate!()`.
- If you add new SQL files, name them with increasing prefixes (e.g., `0002_add_table.sql`).

## README highlights

- The included README demonstrates example `curl` usage for the `todos` endpoints:
  - `curl -X POST -H 'content-type: application/json' localhost:8000/todos --data '{"note":"My todo"}'`
  - `curl localhost:8000/todos/1)`
