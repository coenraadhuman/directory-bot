FROM rust:1-alpine AS builder

RUN apk add --no-cache musl-dev

WORKDIR /build
COPY . .
# Statically linked, so it runs on any base image
RUN cargo build --release --locked

# FileBot itself needs Java
FROM eclipse-temurin:21-jre-jammy

RUN apt-get update && apt-get install -y gosu tzdata
RUN curl -fsSL "https://raw.githubusercontent.com/filebot/plugins/master/gpg/maintainer.pub" | gpg --dearmor --output "/usr/share/keyrings/filebot.gpg"  \
     && echo "deb [arch=all signed-by=/usr/share/keyrings/filebot.gpg] https://get.filebot.net/deb/ universal main" > /etc/apt/sources.list.d/filebot.list \
     && apt-get update \
     && apt-get install -y --install-recommends filebot \
     && which filebot

COPY src/docker/directory-bot.properties /config/directory-bot.properties
COPY --from=builder /build/target/release/directory-bot /app/directory-bot
COPY --chmod=755 src/docker/entrypoint.sh /entrypoint.sh

ENTRYPOINT ["/entrypoint.sh", "/app/directory-bot"]
