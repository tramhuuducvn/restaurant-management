# Expense Tracker — Project Guide

A personal expense tracker: log purchases, set monthly budgets, review spending. Goals: low memory and CPU usage, production-grade code, deployable to Render.

## Stack (decided — do not change without asking)

- **Backend:** Rust, Axum 0.8, Tokio, SQLx (PostgreSQL, runtime queries via `query_as`, no compile-time DB required), argon2 for password hashing, JWT (HS256) for auth, tracing for logs.
- **Frontend:** Svelte 5 + TypeScript + Vite (SPA). No JavaScript files in `frontend/src`.
- **Database:** PostgreSQL. Schema changes go in `backend/migrations/` as numbered SQL files.
- **Deploy:** Two Docker images, each with its own Dockerfile. `backend/Dockerfile` builds the Rust API into a slim runtime. `frontend/Dockerfile` builds the SPA and serves it with nginx, which proxies `/api` to the backend. Both run as Render Docker web services; the database is an external PostgreSQL (not a Render database). Defined in `render.yaml`.

## Layout

```
backend/            Rust crate (Axum API)
  src/main.rs       startup, router, graceful shutdown
  src/config.rs     env-based config (fails fast on missing/weak values)
  src/error.rs      AppError → HTTP response mapping
  src/auth.rs       password hashing, JWT, AuthUser extractor
  src/routes/       auth, categories, expenses, budgets (incl. monthly summary)
  migrations/       SQL migrations (run automatically at startup)
frontend/           Svelte + TS SPA
  src/lib/api.ts    typed API client
  src/lib/money.ts  cents formatting/parsing, month helpers
  src/routes/...    pages
  Dockerfile        API image
frontend/
  Dockerfile        web image (nginx)
  nginx/            nginx config template
render.yaml
docker-compose.yml  local PostgreSQL, API, and web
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
docker build -t expense-api ./backend
docker build -t expense-web ./frontend
```

## Scope (personal MVP)

- Register / login / current user (sign-up seeds default categories)
- Expenses: amount (integer cents), date, category (optional), merchant, note; list with month/category/search filters, paged; CSV export
- Categories: user-owned, optional recurring monthly limit; deleting one keeps its expenses as uncategorized
- Monthly budget (total per calendar month) and a summary endpoint: spent, remaining, per-category usage, per-day totals
- Out of scope for now: multi-currency, recurring expenses, sharing between users, bank imports, receipts, email

## Conventions

- Errors: handlers return `Result<T, AppError>`. Never leak SQL or internal error text to clients; log them with `tracing`.
- Validation happens in the handler layer before hitting the DB; return `400` with a JSON `{ "error": "..." }` body.
- Authorization: every `/api` route except `/api/auth/*` and `/healthz` requires a valid `Authorization: Bearer <jwt>` header.
- Secrets: never commit `.env`. Only `.env.example` is committed. `JWT_SECRET` must be at least 32 characters; the app refuses to start otherwise.
- Money is always integer cents (`BIGINT`); never use floats for amounts.
- Every expense/category/budget query filters by `user_id`; other users' rows return 404.
- Keep dependencies minimal. Add a crate only when it's clearly needed, and state why.
- Run `cargo fmt`, `cargo clippy -D warnings`, and `npm run check` before calling work done.

## Known gaps (acceptable for demo, fix before real use)

- No rate limiting on login yet.
- No refresh tokens; JWT expires after 12 hours.
- No email verification or password reset.

## Deployment notes (Render)

- The database is external (not Render-managed); provide `DATABASE_URL` with TLS (`sslmode=require`) in the Render dashboard.
- The free web services spin down when idle, so the first request can be slow.
- `BACKEND_URL` on the web service must be the API's public URL with no trailing slash.
- Pushing to GitHub and creating Render resources are done by the owner. Do not run them without explicit confirmation.
