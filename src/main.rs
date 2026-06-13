#[cfg(feature = "ftdi-screen")]
use home_power_monitor::setup_ftdi_screen_agent;
use home_power_monitor::{init_tracing, print_metadata, setup_agents};
use tracing::info;

#[tokio::main]
async fn main() {
    init_tracing();
    print_metadata();
    info!("Starting Home Power Monitor");

    #[cfg(feature = "ftdi-screen")]
    setup_ftdi_screen_agent().await;
    #[cfg(feature = "terminal-buttons")]
    home_power_monitor::setup_terminal_buttons().await;

    #[cfg(feature = "pi-buttons")]
    let _handler = home_power_monitor::setup_gpio_buttons().await;

    setup_agents().await;
    info!("Home Power Monitor is running");
    tokio::signal::ctrl_c().await.unwrap();
}
