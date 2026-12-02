# Monnoly: one small image with the server and the built web app.
#   docker build -f deploy/Dockerfile -t monnoly .

# ---- web app ----
FROM node:22-bookworm-slim AS web
RUN npm install -g pnpm@11.5.2
WORKDIR /src/web
COPY web/package.json web/pnpm-lock.yaml web/pnpm-workspace.yaml ./
RUN pnpm install --frozen-lockfile
COPY web/ ./
RUN pnpm build

# ---- server ----
FROM rust:1-bookworm AS server
WORKDIR /src
COPY Cargo.toml Cargo.lock ./
COPY crates ./crates
RUN cargo build --release -p monnoly-server

# ---- runtime ----
FROM debian:bookworm-slim
RUN apt-get update \
 && apt-get install -y --no-install-recommends ca-certificates tini tzdata \
 && rm -rf /var/lib/apt/lists/* \
 && useradd --system --uid 1000 --home /data monnoly \
 && mkdir -p /data && chown monnoly /data
COPY --from=server /src/target/release/monnoly /usr/local/bin/monnoly
COPY --from=web /src/web/build /app/web
ENV MONNOLY_DATA_DIR=/data \
    MONNOLY_WEB_DIR=/app/web \
    MONNOLY_BIND=0.0.0.0:8789 \
    RUST_LOG=monnoly=info,tower_http=warn
USER monnoly
VOLUME /data
EXPOSE 8789
HEALTHCHECK --interval=30s --timeout=5s --start-period=10s --retries=3 CMD ["monnoly", "healthcheck"]
ENTRYPOINT ["/usr/bin/tini", "--"]
CMD ["monnoly"]
