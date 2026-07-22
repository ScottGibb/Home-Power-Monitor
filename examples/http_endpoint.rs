//! Manual HTTP API smoke test.
//!
//! Start the monitor with the `http` feature enabled, then run:
//!
//! ```sh
//! cargo run --example http_endpoint
//! ```
//!
//! After checking the read-only routes, the example waits one second and presses the
//! configured screen's `next-screen` button through the HTTP API.

use std::{net::SocketAddr, time::Duration};

use home_power_monitor::agents::http_agent::{HttpConfig, types::DisplayRequest};
use reqwest::Client;

const ENDPOINTS: &[&str] = &[
    "/version",
    "/api/v1/power/instant",
    "/api/v1/power/average",
    "/api/v1/energy/today",
    "/api/v1/energy/lifetime",
    "/api/v1/cost/today",
];

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();
    let config = envy::from_env::<HttpConfig>()
        .expect("Failed to parse HTTP configuration from environment");
    let address = SocketAddr::new(config.bind_address, config.port).to_string();
    let client = Client::new();

    for endpoint in ENDPOINTS {
        let url = format!("http://{address}{endpoint}");
        println!("GET {url}");
        let response = client
            .get(&url)
            .send()
            .await
            .expect("HTTP request should succeed");
        let status = response.status();
        let body = response
            .text()
            .await
            .expect("HTTP response body should be readable");
        println!("{status}\n{body}\n");
    }

    println!("Waiting one second before pressing the next-screen button...");
    tokio::time::sleep(Duration::from_secs(1)).await;

    let button_url = format!("http://{address}/api/v1/buttons/next-screen");
    println!("POST {button_url}");
    let response = client
        .post(button_url)
        .send()
        .await
        .expect("Button press request should succeed");
    println!("{}\n", response.status());

    post_display(
        &client,
        &address,
        DisplayRequest::Custom {
            title: "HTTP test".to_string(),
            content: "Custom message".to_string(),
        },
    )
    .await;

    println!("Waiting three seconds before sending an error message...");
    tokio::time::sleep(Duration::from_secs(3)).await;

    post_display(
        &client,
        &address,
        DisplayRequest::Error {
            message: "HTTP test error".to_string(),
        },
    )
    .await;
}

async fn post_display(client: &Client, address: &str, request: DisplayRequest) {
    let url = format!("http://{address}/api/v1/display");
    println!("POST {url}");
    let response = client
        .post(url)
        .json(&request)
        .send()
        .await
        .expect("Display update request should succeed");
    println!("{}\n", response.status());
}
