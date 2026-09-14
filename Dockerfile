# Stage 0: Base image with common dependencies
FROM rust:bookworm AS base

RUN apt-get update && apt-get install --no-install-recommends -y \
    pkg-config=1.8.1-1 \
    libssl-dev=3.0.20-1~deb12u2 \
    libusb-1.0-0-dev=2:1.0.26-1 \
    libftdi1-2=1.5-6+b2 \
    libftdi1-dev=1.5-6+b2 \
    git=1:2.39.5-0+deb12u3 \
    bash=5.2.15-2+b13 \
    && rm -rf /var/lib/apt/lists/*

# Stage 1: Build the application
FROM base AS builder

WORKDIR /app

ARG FEATURES="mqtt database pi-screen pi-buttons pir presence"
COPY examples examples
COPY .sqlx .sqlx
COPY .git .git
COPY src src
COPY Cargo.toml Cargo.lock ./

RUN cargo build --release --no-default-features --features "${FEATURES}"

# Stage 2: Production runtime
FROM debian:bookworm-slim AS prod

RUN apt-get update && apt-get install --no-install-recommends -y \
    libssl3=3.0.20-1~deb12u2 \
    libusb-1.0-0=2:1.0.26-1 \
    libftdi1-2=1.5-6+b2 \
    ca-certificates=20250419~deb12u1 \
    && rm -rf /var/lib/apt/lists/*

COPY --from=builder /app/target/release/home-power-monitor \
    /usr/local/bin/home_power_monitor

CMD ["home_power_monitor"]

# Stage 3: Development runtime
FROM base AS dev

WORKDIR /app

COPY . .

CMD ["sleep", "infinity"]
