# Stage 0: Base image with common dependencies
FROM --platform=$BUILDPLATFORM rust:bookworm AS base

RUN apt-get update && apt-get install --no-install-recommends -y \
    pkg-config=1.8.1-1 \
    libssl-dev=3.0.* \
    libusb-1.0-0-dev=2:1.0.26-1 \
    libftdi1-2=1.5-6+b2 \
    libftdi1-dev=1.5-6+b2 \
    git=1:2.39.* \
    bash=5.2.* \
    && rm -rf /var/lib/apt/lists/*

# Stage 1: Build the application
FROM base AS builder

# Run Cargo and its Git dependencies natively, including for 32-bit Pi images.
ARG BUILDARCH
ARG TARGETARCH
RUN if [ "$BUILDARCH" != "$TARGETARCH" ]; then \
        case "$TARGETARCH" in \
            arm) arch=armhf; gcc=arm-linux-gnueabihf; rust=armv7-unknown-linux-gnueabihf ;; \
            arm64) arch=arm64; gcc=aarch64-linux-gnu; rust=aarch64-unknown-linux-gnu ;; \
            *) exit 1 ;; \
        esac && \
        dpkg --add-architecture "$arch" && apt-get update && \
        apt-get install --no-install-recommends -y \
            "gcc-$gcc=4:12.*" "libc6-dev:$arch=2.36-*" "libftdi1-dev:$arch=1.5-6+b2" && \
        rm -rf /var/lib/apt/lists/* && \
        rustup target add "$rust" && \
        printf '[build]\ntarget = "%s"\n[target.%s]\nlinker = "%s-gcc"\n' "$rust" "$rust" "$gcc" > "$CARGO_HOME/config.toml"; \
    fi

WORKDIR /app

ARG FEATURES="mqtt database pi-screen pi-buttons pir presence"
COPY examples examples
COPY .sqlx .sqlx
COPY .git .git
COPY src src
COPY Cargo.toml Cargo.lock ./

RUN cargo install --locked --path . --root /out --no-default-features --features "${FEATURES}"

# Stage 2: Production runtime
FROM debian:bookworm-slim AS prod

RUN apt-get update && apt-get install --no-install-recommends -y \
    libssl3=3.0.* \
    libusb-1.0-0=2:1.0.26-1 \
    libftdi1-2=1.5-6+b2 \
    ca-certificates=20* \
    && rm -rf /var/lib/apt/lists/*

COPY --from=builder /out/bin/home-power-monitor \
    /usr/local/bin/home_power_monitor

CMD ["home_power_monitor"]

# Stage 3: Development runtime
FROM base AS dev

WORKDIR /app

COPY . .

CMD ["sleep", "infinity"]
