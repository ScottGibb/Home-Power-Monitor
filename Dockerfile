# Stage 0: Base image with common dependencies
FROM rust:bookworm AS base

RUN apt-get update && apt-get install -y \
    pkg-config \
    libssl-dev \
    libusb-1.0-0-dev \
    libftdi1-2 \
    libftdi1-dev \
    git \
    bash \
    && rm -rf /var/lib/apt/lists/*

# Stage 1: Build the application
FROM base AS builder

WORKDIR /app

ARG FEATURES="mqtt database pi-screen pi-buttons pir"
COPY examples examples
COPY .git .git
COPY src src
COPY Cargo.toml Cargo.lock ./

RUN cargo build --release --no-default-features --features "${FEATURES}"

# Stage 2: Production runtime
FROM debian:bookworm-slim AS prod

RUN apt-get update && apt-get install -y \
    libssl3 \
    libusb-1.0-0 \
    libftdi1-2 \
    ca-certificates \
    && rm -rf /var/lib/apt/lists/*

COPY --from=builder /app/target/release/home_power_monitor \
    /usr/local/bin/home_power_monitor

CMD ["home_power_monitor"]

# Stage 3: Development runtime
FROM base AS dev

WORKDIR /app

COPY . .

CMD ["sleep", "infinity"]