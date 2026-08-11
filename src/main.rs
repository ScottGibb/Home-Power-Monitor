#[cfg(feature = "ftdi-screen")]
use home_power_monitor::setup_ftdi_screen_agent;
use home_power_monitor::{agents::postmaster, init_tracing, print_metadata, setup_agents};
use tracing::{info, warn};

#[tokio::main]
async fn main() {
    init_tracing();
    print_metadata();
    info!("Starting Home Power Monitor");

    info!("Loading environment variables from .env file");
    match dotenvy::dotenv() {
        Ok(path) => {
            info!("Successfully loaded environment from: {:?}", path);
        }
        Err(dotenvy::Error::Io(e)) if e.kind() == std::io::ErrorKind::NotFound => {
            warn!(
                "No .env file found at project root. Falling back to system environment variables."
            );
        }
        Err(e) => {
            warn!("Failed to read .env file: {:?}", e);
        }
    }

    #[cfg(feature = "ftdi-screen")]
    setup_ftdi_screen_agent().await;
    #[cfg(feature = "terminal-buttons")]
    home_power_monitor::setup_terminal_buttons().await;

    #[cfg(feature = "pi-buttons")]
    let _handler = home_power_monitor::setup_gpio_buttons().await;

    #[cfg(feature = "http")]
    let _http_state = home_power_monitor::setup_http_endpoint().await;

    setup_agents().await;

    info!("Home Power Monitor is running");
    tokio::signal::ctrl_c().await.expect("This should not fail");
    let diagnostics = postmaster::get_diagnostics();
    warn!(
        "Diagnostics: Messages Sent: {:?}",
        diagnostics.messages_sent
    );
    warn!(
        "Diagnostics: Failed Messages: {:?}",
        diagnostics.send_failures
    );
    info!("Home Power Monitor is shutting down");
}
