# Production image: one binary serving web, queue (`queue:work`) and scheduler
# (`schedule:work`), see docker-compose.prod.yml. Dev uses Dockerfile.dev.
# LARAVEL-RUST-UPGRADE: compare with an official laravel-rust Dockerfile/deploy guide if one ships.

FROM node:24-bookworm-slim AS assets
WORKDIR /app
COPY package.json package-lock.json ./
RUN npm ci
COPY vite.config.ts tsconfig.json ./
COPY resources ./resources
COPY public ./public
RUN npm run build

FROM rust:1-bookworm AS binary
WORKDIR /app
# Dependencies first, against a stub crate, so source edits don't recompile them.
COPY Cargo.toml Cargo.lock build.rs ./
COPY .cargo ./.cargo
RUN mkdir -p src database/migrations database/schema \
    && echo 'fn main() {}' > src/main.rs \
    && touch src/lib.rs \
    && cargo build --release --locked \
    && rm -rf src
COPY src ./src
COPY database ./database
COPY resources/views ./resources/views
RUN touch src/main.rs src/lib.rs && cargo build --release --locked

FROM debian:bookworm-slim
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates curl sqlite3 \
    && rm -rf /var/lib/apt/lists/* \
    && groupadd --gid 1000 soul \
    && useradd --uid 1000 --gid soul --no-create-home --shell /usr/sbin/nologin soul
WORKDIR /app
COPY --from=binary /app/target/release/soul-rust ./soul-rust
COPY --from=assets /app/public ./public
COPY resources/views ./resources/views
RUN rm -f public/hot \
    && mkdir -p storage/app storage/logs \
    && chown -R soul:soul storage
USER soul
ENV SERVER_HOST=0.0.0.0 \
    SERVER_PORT=8000
EXPOSE 8000
HEALTHCHECK --interval=30s --timeout=5s --start-period=10s --retries=3 \
    CMD curl -fsS http://127.0.0.1:8000/up || exit 1
ENTRYPOINT ["/app/soul-rust"]
