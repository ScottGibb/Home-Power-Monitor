use crate::agents::{
    Addresses,
    http_agent::{HttpConfig, routes::RouterConfig},
};

pub fn get_http_config() -> HttpConfig {
    envy::from_env::<HttpConfig>().expect("Failed to parse HTTP configuration from environment")
}

pub fn get_http_router_config() -> RouterConfig {
    let mut screen_receivers = Vec::new();
    #[cfg(feature = "mock-screen")]
    screen_receivers.push(Addresses::MockScreen);
    #[cfg(feature = "ftdi-screen")]
    screen_receivers.push(Addresses::FtdiScreen);
    #[cfg(feature = "pi-screen")]
    screen_receivers.push(Addresses::PiScreen);

    RouterConfig { screen_receivers }
}
