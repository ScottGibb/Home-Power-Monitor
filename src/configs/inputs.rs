use std::{collections::HashMap, time::Duration};

use jsy_mk_194_rs::types::Baudrate;

#[cfg(feature = "pi-buttons")]
use crate::agents::inputs::buttons::gpio_buttons;
use crate::agents::{
    Addresses,
    inputs::{
        buttons::{Button, terminal_command_agent::TerminalButtonConfig},
        power_meter_agent,
    },
};

pub fn get_terminal_button_configs() -> TerminalButtonConfig {
    let mut keymap = HashMap::new();

    // Map the env var strings directly to their variants
    let env_mappings = [
        ("NEXT_SCREEN_KEY", Button::NextScreen),
        ("PREVIOUS_SCREEN_KEY", Button::PreviousScreen),
        ("TOGGLE_BACKLIGHT_KEY", Button::ToggleBacklight),
        ("TURN_ON_BACKLIGHT_KEY", Button::TurnOnBacklight),
        ("TURN_OFF_BACKLIGHT_KEY", Button::TurnOffBacklight),
    ];

    for (env_var, variant) in env_mappings {
        // If the environment variable exists, insert its value as the key
        if let Ok(input_key) = std::env::var(env_var) {
            keymap.insert(input_key, variant);
        }
    }

    keymap
}

#[cfg(feature = "pi-buttons")]
pub fn get_gpio_button_configs() -> Vec<gpio_buttons::Config> {
    use crate::agents::inputs::buttons::gpio_buttons;
    let mut subscribers = vec![];
    #[cfg(feature = "pi-screen")]
    subscribers.push(Addresses::PiScreen);
    #[cfg(feature = "ftdi-screen")]
    subscribers.push(Addresses::FtdiScreen);
    #[cfg(feature = "mock-screen")]
    subscribers.push(Addresses::MockScreen);
    #[cfg(feature = "pir")]
    subscribers.push(Addresses::ScreenWatchDog);
    vec![
        gpio_buttons::Config {
            button: Button::NextScreen,
            button_pin: 23,
            subscribers: subscribers.clone(),
            debounce: Duration::from_millis(50),
        },
        gpio_buttons::Config {
            button: Button::PreviousScreen,
            button_pin: 24,
            subscribers: subscribers.clone(),
            debounce: Duration::from_millis(50),
        },
        gpio_buttons::Config {
            button: Button::ToggleBacklight,
            button_pin: 25,
            subscribers: subscribers.clone(),
            debounce: Duration::from_millis(50),
        },
        #[cfg(feature = "pir")]
        gpio_buttons::Config {
            button: Button::TurnOnBacklight,
            button_pin: 7,
            subscribers: subscribers.clone(),
            debounce: Duration::from_millis(50),
        },
    ]
}

pub fn get_power_meter_config() -> power_meter_agent::Config {
    let mut receivers = Vec::new();
    receivers.push(Addresses::AverageAgent);
    receivers.push(Addresses::Accumalator);
    #[cfg(feature = "csv")]
    receivers.push(Addresses::CSV);
    #[cfg(feature = "mqtt")]
    receivers.push(Addresses::MQTT);
    #[cfg(feature = "mock-screen")]
    receivers.push(Addresses::MockScreen);
    #[cfg(feature = "ftdi-screen")]
    receivers.push(Addresses::FtdiScreen);
    #[cfg(feature = "pi-screen")]
    receivers.push(Addresses::PiScreen);
    #[cfg(feature = "database")]
    receivers.push(Addresses::Database);

    let mut config = envy::from_env::<power_meter_agent::Config>()
        .expect("Failed to parse power meter config from environment");
    config.receivers = receivers;
    config
}
