FROM rust:1-alpine AS builder

RUN apk add --no-cache musl-dev

WORKDIR /build
COPY . .
# Statically linked, so it runs on any base image
RUN cargo build --release --locked

FROM debian:bookworm-slim

RUN apt-get update \
    && apt-get install -y --no-install-recommends gosu tzdata \
    && rm -rf /var/lib/apt/lists/*

COPY src/docker/directory-bot.properties /config/directory-bot.properties
COPY --from=builder /build/target/release/directory-bot /app/directory-bot
COPY --chmod=755 src/docker/entrypoint.sh /entrypoint.sh

ENTRYPOINT ["/entrypoint.sh", "/app/directory-bot"]
