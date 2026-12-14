# Jira Clone

A lightweight Jira-style issue tracker. Rust (Axum + PostgreSQL) backend, TypeScript + Svelte frontend, one Docker image, deployable to Render.

## Features (demo)

- Register / sign in (Argon2id password hashing, JWT sessions)
- Projects with a key (e.g. `DEMO`)
- Issues with auto-numbered keys (`DEMO-1`, `DEMO-2`…), status, priority, description
- Kanban board: drag issues between columns or use the status dropdown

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

## Production build (single container)

```bash
docker build -t jira-clone .
docker run --rm -p 8081:8081 \
  -e DATABASE_URL=postgres://jira:jira_dev_password@host.docker.internal:5432/jira \
  -e JWT_SECRET="$(openssl rand -base64 48)" \
  jira-clone
```

The image serves the API under `/api`, a health check at `/healthz`, and the built frontend for every other path. Migrations run automatically on startup.

## Deploy to Render

1. Push this repository to GitHub.
2. In Render: **New → Blueprint**, select the repository. `render.yaml` creates a PostgreSQL database and a Docker web service, and generates `JWT_SECRET`.
3. Open the service URL once it is live.

Notes for the free plan: the database expires after 30 days, and the web service sleeps after inactivity (the first request then takes a few seconds).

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
Dockerfile   Multi-stage build: frontend → backend → slim runtime
render.yaml  Render Blueprint
CLAUDE.md    Project conventions for AI-assisted development
```

## Known limitations

- Any signed-in user can see and edit every project (no membership or roles yet).
- No rate limiting on login, no password reset or email verification.
- List endpoints return up to 500 rows without pagination.
