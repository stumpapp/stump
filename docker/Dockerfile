# ------------------------------------------------------------------------------
# PDFium Stage
# ------------------------------------------------------------------------------

FROM debian:bookworm-slim AS pdfium

ARG TARGETARCH

# Update and install curl and tar
RUN --mount=type=cache,target=/var/cache/apt --mount=type=cache,target=/var/lib/apt \
    apt-get update && apt-get install -y curl tar

# Download and extract the PDFium binaries
RUN set -ex; \
    mkdir -p pdfium; \
    if [ "$TARGETARCH" = "amd64" ]; then \
    curl -sLo pdfium.tgz https://github.com/bblanchon/pdfium-binaries/releases/download/chromium/7763/pdfium-linux-x64.tgz; \
    elif [ "$TARGETARCH" = "arm64" ]; then \
    curl -sLo pdfium.tgz https://github.com/bblanchon/pdfium-binaries/releases/download/chromium/7763/pdfium-linux-arm64.tgz; \
    fi; \
    tar -xzvf pdfium.tgz -C ./pdfium; \
    rm pdfium.tgz

# We need to validate the sha of the libpdfium.so file:
# amd64 -> 727145701ce5bb0344c389071b7aa8f1e15ae81a
# arm64 -> c23942df3dc35f95a7bfa75fc52a480e77b5b0ca
RUN set -ex; \
    if [ "$TARGETARCH" = "amd64" ]; then \
    echo "727145701ce5bb0344c389071b7aa8f1e15ae81a /pdfium/lib/libpdfium.so" | sha1sum -c -; \
    elif [ "$TARGETARCH" = "arm64" ]; then \
    echo "c23942df3dc35f95a7bfa75fc52a480e77b5b0ca /pdfium/lib/libpdfium.so" | sha1sum -c -; \
    else \
    echo "Unsupported architecture: $TARGETARCH"; \
    exit 1; \
    fi

# ------------------------------------------------------------------------------
# Frontend Build Stage
# ------------------------------------------------------------------------------

FROM node:24.20-alpine3.23 AS frontend
ARG TARGETARCH

WORKDIR /app

COPY . .

# We need to install git for yarn to work (we have git dependencies)
RUN apk add --no-cache git

RUN corepack enable

RUN --mount=type=cache,target=/usr/local/yarn/.cache,id=${TARGETARCH} \
    # https://github.com/nodejs/docker-node/issues/1335
    # see also https://github.com/yarnpkg/berry/issues/1803#issuecomment-2118168675 !!
    YARN_ENABLE_GLOBAL_CACHE=false YARN_CACHE_FOLDER=/usr/local/yarn/.cache YARN_HTTP_TIMEOUT=5m yarn install --immutable --mode=skip-build && \
    yarn workspaces focus @stump/web && \
    yarn workspace @stump/web build && \
    mv ./apps/web/dist/ ./build && \
    if [ ! -d "./build" ] || [ ! "$(ls -A ./build)" ]; then exit 1; fi

# ------------------------------------------------------------------------------
# Cargo Build Stage
# ------------------------------------------------------------------------------

FROM rust:1.97-bookworm AS builder

ARG GIT_REV
ARG BUILD_CHANNEL
ARG TARGETARCH

ENV GIT_REV=${GIT_REV}
ENV BUILD_CHANNEL=${BUILD_CHANNEL}

RUN --mount=type=cache,target=/var/cache/apt --mount=type=cache,target=/var/lib/apt \
    apt-get update && apt-get install -y \
    build-essential \
    cmake \
    wget \
    git \
    libssl-dev \
    pkg-config \
    curl \
    libsqlite3-dev;

# Cargo build for stump
WORKDIR /app

COPY . .


RUN --mount=type=cache,target=/usr/local/cargo/registry,id=${TARGETARCH} \
    --mount=type=cache,target=/app/target,id=${TARGETARCH} \
    ./docker/build_server.sh && \
    cp ./target/release/stump_server ./stump_server

# ------------------------------------------------------------------------------
# Final Stage
# ------------------------------------------------------------------------------

FROM gcr.io/distroless/cc-debian12:debug

ARG PORT=10801

LABEL org.opencontainers.image.title="Stump" \
    org.opencontainers.image.description="A free and open source comics, manga and digital book server with OPDS support" \
    org.opencontainers.image.source="https://github.com/stumpapp/stump" \
    org.opencontainers.image.url="https://stumpapp.dev" \
    org.opencontainers.image.documentation="https://stumpapp.dev/docs" \
    org.opencontainers.image.licenses="MIT" \
    org.opencontainers.image.vendor="stumpapp"

RUN [ "/busybox/ln", "-s", "/busybox/sh", "/bin/sh" ]
RUN ln -s /busybox/env /usr/bin/env

RUN mkdir -p /config /data \
    # root owns the directories and assumes group 0
    && chown root:0 /config /data \
    # gives the owner and group perms for r/w/x, others get r/x
    && chmod 775 /config /data

COPY --from=builder /app/stump_server /app/stump
COPY --from=pdfium /pdfium /opt/pdfium
COPY --from=frontend /app/build /app/client
COPY --chmod=755 docker/entrypoint.sh /entrypoint.sh

# Default Stump environment variables
ENV STUMP_CONFIG_DIR=/config \
    STUMP_CLIENT_DIR=/app/client \
    STUMP_PROFILE=release \
    STUMP_PORT=${PORT} \
    STUMP_IN_DOCKER=true \
    PDFIUM_PATH=/opt/pdfium/lib/libpdfium.so \
    API_VERSION=v1 \
    TZ=UTC

WORKDIR /app

EXPOSE ${PORT}

ENTRYPOINT ["/entrypoint.sh"]
