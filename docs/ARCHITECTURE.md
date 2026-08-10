# Home Power Monitor Architecture

This document describes the implementation details that sit beneath the high-level actor overview in the [project README](./README.md). It focuses on the two places where the application crosses an architectural boundary: moving display work from Tokio into the synchronous FTDI driver, and exposing actor state and commands through Axum.

## FTDI Async and Synchronous Boundary

![FTDI async and synchronous boundary](./docs/ftdi-async-sync.drawio.svg)

Most screen implementations can be driven directly by an async `ScreenAgent`. The FTDI implementation is different because the FTDI device and its pin-backed LCD driver are synchronous and must remain owned by one execution context.

During startup, [`setup_ftdi_screen_agent()`](./src/lib.rs) creates a bounded Tokio MPSC channel with capacity for 100 messages. The two sides of the boundary have separate responsibilities:

- `FtdiScreenAgent` remains in the normal PostHaste async actor system. It receives power, energy, cost, database, button, and custom display messages, updates its presentation state, and sends an `FtdiMessage` through the channel.
- The channel carries either `UpdateDisplay(ScreenData)` or `SetBacklightState(BacklightState)`. This keeps the interface across the boundary small and explicit.
- A dedicated `tokio::task::spawn_blocking` task owns the concrete `FtdiScreen`. It receives channel messages and performs all operations against the synchronous FTDI device.

This arrangement prevents the FTDI driver from blocking an async runtime worker and avoids sharing a non-thread-safe hardware object between actors. The actor can still await channel capacity for display updates, while backlight changes use `try_send` and return an error immediately if the channel cannot accept the command.

## HTTP Agent and Route Flow

![HTTP agent and routes](./docs/http-agent-routes.drawio.svg)

The HTTP implementation bridges two communication models: PostHaste messages continuously push new readings through the application, while HTTP clients pull snapshots or submit commands on demand.

The read path works as follows:

1. The HTTP state agent listens for the latest power, energy, and cost updates from the actor system.
2. These values are kept in a shared snapshot that the HTTP routes can read.
3. GET requests return the latest available value as JSON, or `503 Service Unavailable` when the requested data is not yet available.

## HTTP Route Map

![HTTP routes](./docs/http-routes.drawio.svg)

The API separates snapshot reads from commands sent into the actor system:

| Method | Path                       | Purpose                                                    | Successful response              |
|--------|----------------------------|------------------------------------------------------------|----------------------------------|
| `GET`  | `/version`                 | Return build and source-control metadata                   | `200 OK` with version JSON       |
| `GET`  | `/api/v1/power/instant`    | Return the latest active-power reading                     | `200 OK` with `{ "watts": ... }` |
| `GET`  | `/api/v1/power/average`    | Return the latest rolling average                          | `200 OK` with `{ "watts": ... }` |
| `GET`  | `/api/v1/energy/today`     | Return today's accumulated energy                          | `200 OK` with `{ "kwh": ... }`   |
| `GET`  | `/api/v1/energy/lifetime`  | Return lifetime accumulated energy                         | `200 OK` with `{ "kwh": ... }`   |
| `GET`  | `/api/v1/cost/today`       | Return today's cost in pounds sterling                     | `200 OK` with `{ "gbp": "..." }` |
| `GET`  | `/api/v1/display`          | Read the latest display message reported by a screen actor | `200 OK`                         |
| `POST` | `/api/v1/display`          | Send a titled message to each screen                       | `202 Accepted`                   |
| `POST` | `/api/v1/buttons/{button}` | Send a screen-navigation or backlight command              | `202 Accepted`                   |

The data GET routes return `503 Service Unavailable` until their corresponding snapshot value is available. This includes the display route before a screen actor has reported an update. Every display actor config accepts a list of listener addresses. The shared screen configuration adds `Addresses::HttpAgent` when the `http` feature is enabled and otherwise supplies an empty vector. After updating its display, each actor sends its final `ScreenMessage` to every configured listener. The POST routes return `503` when no screen receiver is configured or when delivery to a receiver fails. `202 Accepted` means the command was queued for the screen actor; it does not mean the physical display has already finished rendering it.

Malformed display JSON, including messages that exceed the configured screen dimensions, returns `400 Bad Request` with a JSON `error` description.

The manual Rust client in [`examples/http_endpoint.rs`](./examples/http_endpoint.rs) exercises the GET routes, button command, and display message against a running instance.
