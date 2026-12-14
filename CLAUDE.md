# Jira Clone — Project Guide

A lightweight, Jira-style issue tracker. Goals: low memory and CPU usage, production-grade code, deployable to Render.

## Stack (decided — do not change without asking)

- **Backend:** Rust, Axum 0.8, Tokio, SQLx (PostgreSQL, runtime queries via `query_as`, no compile-time DB required), argon2 for password hashing, JWT (HS256) for auth, tracing for logs.
- **Frontend:** Svelte 5 + TypeScript + Vite (SPA). No JavaScript files in `frontend/src`.
- **Database:** PostgreSQL. Schema changes go in `backend/migrations/` as numbered SQL files.
- **Deploy:** One Docker image (multi-stage: build frontend → build Rust binary → slim runtime). The Rust binary serves the API under `/api` and the built frontend for everything else. Render runs it as a Docker web service with a managed Postgres, defined in `render.yaml`.

## Layout

```
backend/            Rust crate (Axum API)
  src/main.rs       startup, router, graceful shutdown
  src/config.rs     env-based config (fails fast on missing/weak values)
  src/error.rs      AppError → HTTP response mapping
  src/auth.rs       password hashing, JWT, AuthUser extractor
  src/routes/       auth, projects, issues handlers
  migrations/       SQL migrations (run automatically at startup)
frontend/           Svelte + TS SPA
  src/lib/api.ts    typed API client
  src/routes/...    pages
Dockerfile
render.yaml
docker-compose.yml  local PostgreSQL
.env.example
```

## Commands

```bash
# Local database
docker compose up -d db

# Backend (reads ../.env or environment variables)
cd backend && cargo run
cd backend && cargo test
cd backend && cargo clippy --all-targets -- -D warnings
cd backend && cargo fmt --check

# Frontend
cd frontend && npm install
cd frontend && npm run dev        # proxies /api to localhost:8081
cd frontend && npm run check      # svelte-check (TypeScript)
cd frontend && npm test           # vitest
cd frontend && npm run build

# Full image
docker build -t jira-clone .
```

## Scope (demo MVP)

- Register / login / current user
- Projects (key + name), any logged-in user can see all projects (no membership model yet)
- Issues per project: title, description, status (`todo`, `in_progress`, `done`), priority (`low`, `medium`, `high`), issue key like `DEMO-12`
- Kanban board: move issues between status columns
- Out of scope for now: sprints, custom workflows, permissions/roles, comments, attachments, realtime, email

## Conventions

- Errors: handlers return `Result<T, AppError>`. Never leak SQL or internal error text to clients; log them with `tracing`.
- Validation happens in the handler layer before hitting the DB; return `400` with a JSON `{ "error": "..." }` body.
- Authorization: every `/api` route except `/api/auth/*` and `/healthz` requires a valid `Authorization: Bearer <jwt>` header.
- Secrets: never commit `.env`. Only `.env.example` is committed. `JWT_SECRET` must be at least 32 characters; the app refuses to start otherwise.
- Issue numbers are allocated atomically per project (`projects.next_issue_number`) inside a transaction.
- Keep dependencies minimal. Add a crate only when it's clearly needed, and state why.
- Run `cargo fmt`, `cargo clippy -D warnings`, and `npm run check` before calling work done.

## Known gaps (acceptable for demo, fix before real use)

- No rate limiting on login yet.
- No refresh tokens; JWT expires after 12 hours.
- No email verification or password reset.

## Deployment notes (Render)

- Render free Postgres databases expire after 30 days; the free web service spins down when idle, so the first request can be slow.
- Pushing to GitHub and creating Render resources are done by the owner. Do not run them without explicit confirmation.
