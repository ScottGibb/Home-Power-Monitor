use crate::agents::{
    Addresses,
    http_agent::{HttpConfig, routes::RouterConfig},
};

#[must_use]
pub fn get_http_config() -> HttpConfig {
    envy::from_env::<HttpConfig>().expect("Failed to parse HTTP configuration from environment")
}

#[must_use]
pub fn get_http_router_config() -> RouterConfig {
    let screen_receivers = vec![
        #[cfg(feature = "mock-screen")]
        Addresses::MockScreen,
        #[cfg(feature = "ftdi-screen")]
        Addresses::FtdiScreen,
        #[cfg(feature = "pi-screen")]
        Addresses::PiScreen,
    ];

    RouterConfig { screen_receivers }
}
