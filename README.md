# Home Power Monitor

[![MegaLinter](https://github.com/ScottGibb/Home-Power-Monitor/workflows/MegaLinter/badge.svg)](https://github.com/ScottGibb/Home-Power-Monitor/blob/main/.github/workflows/mega-linter.yaml)
[![Continuous Build](https://github.com/ScottGibb/Home-Power-Monitor/workflows/Continuous%20Build/badge.svg)](https://github.com/ScottGibb/Home-Power-Monitor/blob/main/.github/workflows/continuous-build.yaml)
[![Continuous Feature Build](https://github.com/ScottGibb/Home-Power-Monitor/workflows/Continuous%20Feature%20Matrix%20Build/badge.svg)](https://github.com/ScottGibb/Home-Power-Monitor/blob/main/.github/workflows/continuous-matrix-build.yaml)
[![Nix Check](https://github.com/ScottGibb/Home-Power-Monitor/workflows/Nix%20Check/badge.svg)](https://github.com/ScottGibb/Home-Power-Monitor/blob/main/.github/workflows/nix-check.yaml)
[![Release Please](https://github.com/ScottGibb/Home-Power-Monitor/workflows/release-please/badge.svg)](https://github.com/ScottGibb/Home-Power-Monitor/blob/main/.github/workflows/release-please.yaml)
[![Build and Release Raspberry Pi Images](https://github.com/ScottGibb/Home-Power-Monitor/actions/workflows/continuous-docker-build.yaml/badge.svg)](https://github.com/ScottGibb/Home-Power-Monitor/actions/workflows/continuous-docker-build.yaml)

An asynchronous actor-based Rust application for monitoring UK mains power usage in real time, calculating running energy and cost totals, and publishing the results to local displays and external systems.

## Summary

![Languages and tools](./docs/languages-and-tools.drawio.svg)

This project is built around small async agents that can be enabled using Cargo features. They provide the following functionality:

- read live power data from a serial-connected meter
- drive a mock screen, FTDI LCD, or Raspberry Pi LCD/button setup
- export readings to CSV, MQTT, or PostgreSQL
- calculate rolling average power plus daily, monthly, and yearly cost views

## System Architecture

[![Actor connectors](https://www.plantuml.com/plantuml/proxy?src=https://raw.githubusercontent.com/ScottGibb/Home-Power-Monitor/main/docs/agents.puml&fmt=svg)](./docs/agents.puml)

The application is structured as a set of small async actors built on top of `post-haste`. Each actor owns one concern and communicates by sending typed messages through the central postmaster.

At startup, `main.rs` initialises tracing, loads `.env`, optionally sets up hardware-specific helpers such as terminal buttons or the FTDI screen task, and then calls `setup_agents()`. That registration step wires together the system based on the enabled Cargo features.

The runtime is broadly split into four layers:

- **Inputs** - [`src/agents/inputs`](./src/agents/inputs/) contains the input side of the system. `PowerMeterAgent` reads live meter data from the JSY device, while `MockPowerMeterAgent` can generate synthetic readings for local development. Button input is handled separately through terminal or GPIO button handlers.
- **Calculators** - [`src/agents/calculators`](./src/agents/calculators/) contains the derived runtime logic. `AverageAgent` keeps a rolling average of active power, `AccumalatorAgent` integrates incoming power readings into daily and lifetime energy totals, and `CostAgent` converts energy data into daily, monthly, and yearly cost values.
- **Exports and persistence** - [`src/agents/exports`](./src/agents/exports/) and [`src/database`](./src/database/) handle output and storage. `CSVExporterAgent`, `MQTTExporterAgent`, and `DatabaseExporter` consume power readings and publish them to external systems. When the database feature is enabled, `DatabaseReaderAgent` also polls derived daily, monthly, and yearly energy totals back out of PostgreSQL for display and cost updates.
- **UI / screen layer** - [`src/agents/screen`](./src/agents/screen/) contains the display logic, while [`src/configs`](./src/configs/) wires feature-dependent configuration together. `ScreenAgent` is the presentation actor. It receives live readings, averages, accumulated energy, database summaries, cost updates, and button presses, then updates whichever display backend is active: mock screen, FTDI LCD, or Raspberry Pi LCD.

In practice the message flow looks like this:

`PowerMeter -> calculators / exporters / screens -> database reader + cost updates -> screen`

That keeps the code modular: new outputs, new displays, or alternative inputs can be added as new actors without having to restructure the rest of the application.

More detailed diagrams and explanations of the FTDI boundary and HTTP API are available in [ARCHITECTURE.md](./docs/ARCHITECTURE.md).

## Feature Flags

The project is designed so that hardware and integration choices can be enabled at compile time.

- `terminal-buttons` - enables keyboard-driven button input for local development
- `mock-screen` - enables the mock display backend for desktop testing
- `mock-power-meter` - generates synthetic readings instead of talking to the real JSY device
- `csv` - enables CSV export of power readings
- `mqtt` - enables MQTT publishing for integrations such as Home Assistant
- `database` - enables PostgreSQL persistence plus database-backed monthly and yearly summaries
- `ftdi-screen` - enables the FT232H LCD display backend
- `pi-screen` - enables the Raspberry Pi GPIO LCD display backend
- `pi-buttons` - enables Raspberry Pi GPIO button input
- `pir` - enables PIR-driven screen watchdog behaviour for turning the Screen backlights on and off
- `presence` - enables Home Assistant presence publishing from PIR/backlight messages (requires `mqtt`)

### Docker Deployment

The system is designed to eventually run in a Docker stack, an example of which can be found in the [Docker examples directory](./examples/docker/). The image configuration is defined mainly through environment variables, with the help of a [`.env`](./.env) file and Docker build arguments.

## Development Experience

This project provides a Nix shell through [`flake.nix`](./flake.nix). It includes most of the tools needed to run and develop the project. The cross compiler currently has to be installed externally.

The repository also includes several GitHub Actions for continuous builds, continuous feature builds, linting, Nix validation, and release automation so the project stays buildable across its supported configurations.

### Nix Development Shell

Enter the development shell with:

```bash
nix develop
```

That shell provides the Rust toolchain from [`rust-toolchain.toml`](./rust-toolchain.toml), native build dependencies such as OpenSSL and libusb, and the Nix tooling used in CI including `alejandra`, `deadnix`, and `statix`.

Useful commands from inside the shell:

```bash
cargo build
cargo test
alejandra --check .
deadnix --fail .
statix check .
```

### Examples

Before developing the full async system, I broke out various parts into smaller examples and worked on them individually before fully actorising them. You can find these in the [`./examples`](./examples/) directory.

## Cross Compilation

The end goal of this system is to run on a Raspberry Pi target, specifically in my case as part of the Home-Lab-Containers project on a Raspberry Pi 3. This can be done as is; however, it is recommended to build the Docker image on a higher-performing Arm64 machine such as a MacBook Pro.

An example of how this can be achieved is by using the cross compiler shown below.

```bash
cross build --release --target aarch64-unknown-linux-gnu
scp target/aarch64-unknown-linux-gnu/release/home-power-monitor pi@pilab.local:/home/pi/projects/Home-Power-Monitor
```

## Deployments

### Docker image to `pihall.local`

Build the Raspberry Pi 3 image from the repository root, save it, and copy it to the Pi:

```bash
docker buildx inspect --bootstrap

SQLX_OFFLINE=false docker buildx build \
  --platform linux/arm64 \
  --target prod \
  --build-arg FEATURES="mqtt database http pi-screen pi-buttons pir presence" \
  --tag home-power-monitor:pi3 \
  --load \
  .

docker save home-power-monitor:pi3 \
  | gzip -c > /tmp/home-power-monitor-pi3.tar.gz

scp /tmp/home-power-monitor-pi3.tar.gz \
  pi@pihall.local:/tmp/

ssh pi@pihall.local \
  'gunzip -c /tmp/home-power-monitor-pi3.tar.gz | docker load'
```

Configure the Pi-side Compose service to use `home-power-monitor:pi3`, then start it with:

```bash
docker compose up -d --no-build
```

There are currently plans for two deployment targets: one using Balena and the other as part of my Home Lab. The links are shown below:

- [Home-Lab-Containers PiHall](https://github.com/ScottGibb/Home-Lab-Containers/tree/main/PiHall)
- [Balena](TODO: Coming Soon)

## Useful Links

- [post-haste](https://github.com/petekubiak/post-haste) - actor framework used to build the async runtime
- [commitment-issues](https://github.com/dysonltd/commitment-issues) - embeds git and build metadata into the binary
- [JSY-MK-194-rs](https://github.com/ScottGibb/JSY-MK-194-rs) - Rust driver for the JSY-MK-194 power meter
- [Home-Power-Monitor-Hardware](https://github.com/ScottGibb/Home-Power-Monitor-Hardware) - KiCad hardware schematics for the matching display and wiring
