use std::{net::SocketAddr, time::Duration};

use home_power_monitor::agents::{http_agent::HttpConfig, screen::screen_message::ScreenMessage};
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
        ScreenMessage::builder()
            .title("HTTP test")
            .content(["Custom message"])
            .build()
            .expect("example display message should fit"),
    )
    .await;

    get_display(&client, &address).await;
}

async fn post_display(client: &Client, address: &str, request: ScreenMessage) {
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

async fn get_display(client: &Client, address: &str) {
    let url = format!("http://{address}/api/v1/display");
    println!("GET {url}");
    let response = client
        .get(url)
        .send()
        .await
        .expect("Display GET request should succeed");
    let status = response.status();
    let body = response
        .text()
        .await
        .expect("Display GET response body should be readable");
    println!("{status}\n{body}\n");
}
