# Stage 1: Build
FROM rust:1.100-slim-bookworm AS builder

RUN apt-get update && apt-get install -y \
    pkg-config \
    libssl-dev \
    musl-tools \
    perl \
    make \
    && rm -rf /var/lib/apt/lists/* \
    && rustup target add x86_64-unknown-linux-musl

WORKDIR /build

# Cache dependency compilation with a placeholder main
COPY Cargo.toml Cargo.lock ./
RUN mkdir src && echo "fn main() {}" > src/main.rs \
    && cargo build --release --locked --target x86_64-unknown-linux-musl || true \
    && rm -rf src

# Build actual binary
COPY . .
RUN cargo build --release --locked --target x86_64-unknown-linux-musl
RUN strip target/x86_64-unknown-linux-musl/release/dreamswarm

# Stage 2: Runtime
FROM alpine:3.22

RUN apk add --no-cache \
    tmux \
    git \
    ripgrep \
    bash \
    ca-certificates \
    tini

# Create non-root user
RUN addgroup -S dreamswarm && adduser -S dreamswarm -G dreamswarm
USER dreamswarm
WORKDIR /home/dreamswarm

# Copy binary
COPY --from=builder /build/target/x86_64-unknown-linux-musl/release/dreamswarm /usr/local/bin/dreamswarm

# Create data directories
RUN mkdir -p .dreamswarm/memory/topics \
             .dreamswarm/memory/transcripts \
             .dreamswarm/daemon/logs \
             .dreamswarm/teams

ENV DREAMSWARM_DATA_DIR=/home/dreamswarm/.dreamswarm
ENV TERM=xterm-256color

ENTRYPOINT ["tini", "--", "dreamswarm"]
CMD ["--help"]
