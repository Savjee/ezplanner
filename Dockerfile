# Build the JS and CSS assets with Vite
FROM node:24-slim AS assets
WORKDIR /build
COPY package.json package-lock.json ./
RUN npm ci
COPY . .
RUN npm run build

# Compile the release binary, with the migrations built in
FROM rust:1.100-slim-trixie AS app
WORKDIR /build
COPY . .
RUN cargo build --release --locked

# The runtime image: one binary plus the files it reads
FROM debian:trixie-slim
WORKDIR /var/www/html

COPY --from=app /build/target/release/ezplanner ./ezplanner
COPY --from=assets /build/public ./public
COPY resources/views ./resources/views
COPY storage ./storage
RUN mkdir -p database/sqlite

ENV APP_ENV=production \
    APP_DEBUG=false \
    SERVER_HOST=0.0.0.0 \
    SERVER_PORT=8080 \
    LOG_CHANNEL=stderr \
    DB_CONNECTION=sqlite \
    DATABASE_URL="sqlite://database/sqlite/database.sqlite?mode=rwc" \
    DB_TIME_PRECISION=0 \
    SESSION_DRIVER=cookie \
    CACHE_STORE=memory \
    QUEUE_CONNECTION=sync

EXPOSE 8080
# Only bash has /dev/tcp. An HTTP check on /up would need the host in APP_URL...
HEALTHCHECK --start-period=30s --start-interval=1s \
    CMD ["bash", "-c", "exec 3<>/dev/tcp/127.0.0.1/8080"]

CMD ["/bin/sh", "-c", "./ezplanner migrate --force && exec ./ezplanner"]
