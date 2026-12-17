# syntax=docker/dockerfile:1

# 1) Build the backend (release, locked dependencies)
FROM rust:1-bookworm AS builder
WORKDIR /app
COPY . ./
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/app/target \
    cargo build --release --locked && \
    cp target/release/expense_tracker_backend /usr/local/bin/server

# 2) Minimal runtime image, non-root. API only; the frontend is a separate service.
FROM debian:bookworm-slim AS runtime
RUN apt-get update \
 && apt-get install -y --no-install-recommends ca-certificates \
 && rm -rf /var/lib/apt/lists/* \
 && useradd --system --uid 10001 --no-create-home app
WORKDIR /app
COPY --from=builder /usr/local/bin/server /app/server

ENV LOG_FORMAT=json \
    HOST=0.0.0.0 \
    PORT=8081
EXPOSE 8081
USER app
ENTRYPOINT ["/app/server"]
