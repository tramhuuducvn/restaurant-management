# Expense Tracker

A personal expense tracker: log what you buy, set a monthly budget, and review where the money goes. Rust (Axum + PostgreSQL) backend, TypeScript + Svelte frontend, one Docker image, deployable to Render.

## Features (demo)

- Register / sign in (Argon2id password hashing, JWT sessions)
- Log expenses in seconds: amount, date, category, merchant, note. Edit or delete anytime.
- Categories (defaults on sign-up, fully editable), each with an optional monthly limit
- Monthly budget with a dashboard showing spent vs. budget, remaining, per-category usage, and daily spending
- Month navigation, filters by category and search text, and CSV export
- Amounts are stored as integer cents (no floating-point rounding errors)

## Local development

Prerequisites: Rust (stable), Node.js 20+, Docker (for PostgreSQL).

```bash
# 1. Database
docker compose up -d db

# 2. Configuration
cp .env.example .env          # then set JWT_SECRET to a 32+ character random string

# 3. Backend (http://localhost:8081)
cd backend
cargo run

# 4. Frontend dev server (http://localhost:5173, proxies /api to the backend)
cd frontend
npm install
npm run dev
```

Run checks:

```bash
cd backend && cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test
cd frontend && npm run check && npm test && npm run build
```

Backend integration tests (`backend/tests/api.rs`) need `DATABASE_URL` pointing at a PostgreSQL server; `sqlx::test` creates a temporary database per test.

## Production images (two services)

The backend and frontend are separate images, each with its own Dockerfile.

```bash
docker build -t expense-api ./backend
docker build -t expense-web ./frontend

docker run --rm -p 8081:8081 \
  -e DATABASE_URL="postgres://user:pass@your-host:5432/expenses?sslmode=require" \
  -e JWT_SECRET="$(openssl rand -base64 48)" \
  expense-api

docker run --rm -p 3000:3000 \
  -e BACKEND_URL=http://host.docker.internal:8081 \
  expense-web
```

- **API image** (`backend/Dockerfile`): Rust binary only, listens on `PORT`, runs migrations on startup, health check at `/healthz`.
- **Web image** (`frontend/Dockerfile`): nginx serving the SPA. It proxies `/api/*` to `BACKEND_URL`, so the browser only talks to one origin.

Or run the whole local stack (database, API, web) with `docker compose up -d --build`, then open http://localhost:3000.

## Deploy to Render

1. Create an external PostgreSQL database (any provider) and copy its connection string. Include TLS, e.g. `?sslmode=require`.
2. Push this repository to GitHub.
3. In Render: **New → Blueprint**, select the repository. `render.yaml` creates two Docker web services: `expense-tracker-api` and `expense-tracker-web`. It generates `JWT_SECRET`.
4. When asked, enter `DATABASE_URL` for the API service and `BACKEND_URL` (the API's public URL, no trailing slash) for the web service.
5. Open the web service URL once it is live.

Notes for the free plan: the web services sleep after inactivity (the first request then takes a few seconds).

## Configuration

| Variable | Required | Default | Purpose |
|---|---|---|---|
| `DATABASE_URL` | yes | — | PostgreSQL connection string |
| `JWT_SECRET` | yes | — | Signing key, at least 32 characters |
| `PORT` | no | `8081` | Listen port (Render sets this) |
| `HOST` | no | `0.0.0.0` | Bind address |
| `STATIC_DIR` | no | `../frontend/dist` | Built frontend directory |
| `DB_MAX_CONNECTIONS` | no | `10` | Connection pool size |
| `LOG_FORMAT` | no | text | `json` for structured logs |
| `RUST_LOG` | no | `info,tower_http=info` | Log filter |

## Project layout

```
backend/     Rust API (src/routes, src/auth.rs, migrations/, tests/)
frontend/    Svelte + TypeScript SPA (src/lib, src/pages, src/components)
backend/Dockerfile   API image (Rust, slim runtime)
frontend/Dockerfile  Web image (Vite build served by nginx, proxies /api)
render.yaml  Render Blueprint
CLAUDE.md    Project conventions for AI-assisted development
```

## Known limitations

- One currency (set `CURRENCY` in `frontend/src/lib/money.ts`); no multi-currency.
- No rate limiting on login, no password reset or email verification.
- Expense lists are paged 50 at a time; CSV export returns the whole filtered set.
