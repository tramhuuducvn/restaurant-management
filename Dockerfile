# syntax=docker/dockerfile:1

# 1) Build the frontend
FROM node:lts-alpine AS frontend
WORKDIR /app/frontend
COPY frontend/package.json frontend/package-lock.json ./
RUN npm ci
COPY frontend/ ./
RUN npm run build

# 2) Build the backend (release, locked dependencies)
FROM rust:1-bookworm AS backend
WORKDIR /app/backend
COPY backend/ ./
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/app/backend/target \
    cargo build --release --locked && \
    cp target/release/jira_clone_backend /usr/local/bin/server

# 3) Minimal runtime image, non-root
FROM debian:bookworm-slim AS runtime
RUN apt-get update \
 && apt-get install -y --no-install-recommends ca-certificates \
 && rm -rf /var/lib/apt/lists/* \
 && useradd --system --uid 10001 --no-create-home app
WORKDIR /app
COPY --from=backend /usr/local/bin/server /app/server
COPY --from=frontend /app/frontend/dist /app/static

ENV STATIC_DIR=/app/static \
    LOG_FORMAT=json \
    HOST=0.0.0.0 \
    PORT=8081
EXPOSE 8081
USER app
ENTRYPOINT ["/app/server"]
