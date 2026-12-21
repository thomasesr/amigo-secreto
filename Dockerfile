# syntax=docker/dockerfile:1

# ---- 1. SvelteKit SPA -------------------------------------------------------
FROM oven/bun:1 AS web
WORKDIR /app/web
COPY web/package.json web/bun.lock ./
RUN bun install --frozen-lockfile
COPY web/ ./
RUN bun run build

# ---- 2. Rust API ------------------------------------------------------------
# Pinned to the trixie variant on purpose: the runtime stage below is the same
# Debian release, so the glibc the binary links against is the one it gets.
FROM rust:1.95-slim-trixie AS server
WORKDIR /app
COPY Cargo.toml Cargo.lock ./
COPY src ./src
COPY migrations ./migrations
# SQLite is compiled from the bundled C sources, hence gcc (already in the
# rust slim image). Cache mounts keep crates.io and target/ across builds.
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/app/target \
    cargo build --release --locked \
    && cp target/release/amigo-secreto /usr/local/bin/amigo-secreto

# ---- 3. Runtime -------------------------------------------------------------
FROM debian:trixie-slim
RUN apt-get update \
    && apt-get install -y --no-install-recommends curl \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --uid 10001 amigo \
    && mkdir -p /data \
    && chown amigo:amigo /data

COPY --from=server /usr/local/bin/amigo-secreto /usr/local/bin/amigo-secreto
COPY --from=web /app/web/build /srv/web

ENV DATABASE_PATH=/data/amigo.db \
    STATIC_DIR=/srv/web \
    PORT=8080 \
    SECURE_COOKIES=false

USER amigo
EXPOSE 8080
VOLUME ["/data"]

HEALTHCHECK --interval=30s --timeout=5s --start-period=5s --retries=3 \
    CMD curl -fsS -o /dev/null "http://127.0.0.1:${PORT}/" || exit 1

CMD ["amigo-secreto"]
