# syntax=docker/dockerfile:1.7

FROM rust:1-slim-bookworm AS builder

SHELL ["/bin/bash", "-o", "pipefail", "-c"]

RUN apt-get update && \
  apt-get install -y --no-install-recommends \
    binaryen \
    ca-certificates \
    curl \
    gnupg \
    pkg-config \
    libssl-dev && \
  curl -fsSL https://deb.nodesource.com/setup_22.x | bash - && \
  apt-get update && \
  apt-get install -y --no-install-recommends nodejs && \
  npm install -g pnpm@9.15.9 && \
  rm -rf /var/lib/apt/lists/*

RUN rustup target add wasm32-unknown-unknown && \
  cargo install trunk --locked

WORKDIR /src
COPY . .

RUN cd apps/web && \
  pnpm install --frozen-lockfile && \
  env -u NO_COLOR TRUNK_COLOR=never trunk build --release --public-url /

RUN cd apps/server && \
  cargo build --release

FROM debian:bookworm-slim AS runtime

RUN apt-get update && \
  apt-get install -y --no-install-recommends ca-certificates && \
  rm -rf /var/lib/apt/lists/* && \
  useradd --create-home --shell /usr/sbin/nologin qni

WORKDIR /opt/qni-webgpu
COPY --from=builder /src/apps/server/target/release/qni-server /usr/local/bin/qni-server
COPY --from=builder /src/apps/web/dist /opt/qni-webgpu/dist

RUN chmod -R a+rX /opt/qni-webgpu /usr/local/bin/qni-server

ENV QNI_WEB_ROOT=/opt/qni-webgpu/dist
USER qni

CMD ["/usr/local/bin/qni-server"]
