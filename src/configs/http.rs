use crate::agents::{
    Addresses,
    http_agent::{HttpConfig, router::RouterConfig},
};

pub fn get_http_config() -> HttpConfig {
    envy::from_env::<HttpConfig>().expect("Failed to parse HTTP configuration from environment")
}

pub fn get_http_router_config() -> RouterConfig {
    let mut button_receivers = Vec::new();
    #[cfg(feature = "mock-screen")]
    button_receivers.push(Addresses::MockScreen);
    #[cfg(feature = "ftdi-screen")]
    button_receivers.push(Addresses::FtdiScreen);
    #[cfg(feature = "pi-screen")]
    button_receivers.push(Addresses::PiScreen);

    RouterConfig { button_receivers }
}
