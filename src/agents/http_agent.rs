//! HTTP API state and Axum routing.

pub mod router;
mod state;
pub mod types;

pub use state::{Config, HttpState, HttpStateAgent};

#[derive(serde::Deserialize)]
pub struct HttpConfig {
    #[serde(rename = "http_bind_address")]
    pub bind_address: std::net::IpAddr,
    #[serde(rename = "http_port")]
    pub port: u16,
}
