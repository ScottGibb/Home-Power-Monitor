use std::time::Duration;

use home_power_monitor::postmaster;

#[tokio::main]
async fn main() {
    use home_power_monitor::agents::{
        Addresses,
        debug_agent::DebugAgent,
        inputs::{
            Button,
            buttons::gpio_buttons::{Config, GpioButtonHandler},
        },
    };

    home_power_monitor::init_tracing();

    postmaster::register_agent!(DebugAgent, DebugAgent, ()).unwrap();

    let _handler = GpioButtonHandler::new(vec![
        Config {
            subscribers: vec![Addresses::DebugAgent],
            button_pin: 23,
            button: Button::NextScreen,
            debounce: Duration::from_millis(50),
        },
        Config {
            subscribers: vec![Addresses::DebugAgent],
            button_pin: 24,
            button: Button::PreviousScreen,
            debounce: Duration::from_millis(50),
        },
    ]);

    // Keep the process alive so GPIO interrupts can fire.
    tokio::signal::ctrl_c().await.unwrap();
}
