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
    #[derive(Debug, serde::Deserialize)]
    struct GpioButtonConfig {
        #[serde(rename = "next_screen_button_pin")]
        next_screen_button_pin: u8,
        #[serde(rename = "previous_screen_button_pin")]
        previous_screen_button_pin: u8,
        #[serde(rename = "toggle_backlight_button_pin")]
        toggle_backlight_button_pin: u8,
        #[serde(rename = "pir_sensor_pin")]
        pir_sensor_pin: Option<u8>,
        #[serde(rename = "button_debounce_milliseconds")]
        button_debounce_milliseconds: u64,
    }
    use crate::agents::inputs::buttons::gpio_buttons;
    let config: GpioButtonConfig =
        envy::from_env().expect("Failed to parse GPIO button config from environment");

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
            button_pin: config.next_screen_button_pin,
            subscribers: subscribers.clone(),
            debounce: Duration::from_millis(config.button_debounce_milliseconds),
        },
        gpio_buttons::Config {
            button: Button::PreviousScreen,
            button_pin: config.previous_screen_button_pin,
            subscribers: subscribers.clone(),
            debounce: Duration::from_millis(config.button_debounce_milliseconds),
        },
        gpio_buttons::Config {
            button: Button::ToggleBacklight,
            button_pin: config.toggle_backlight_button_pin,
            subscribers: subscribers.clone(),
            debounce: Duration::from_millis(config.button_debounce_milliseconds),
        },
        #[cfg(feature = "pir")]
        gpio_buttons::Config {
            button: Button::TurnOnBacklight,
            button_pin: config
                .pir_sensor_pin
                .expect("PIR sensor pin must be set if PIR feature is enabled"),
            subscribers: subscribers.clone(),
            debounce: Duration::from_millis(config.button_debounce_milliseconds),
        },
    ]
}

pub fn get_power_meter_config() -> power_meter_agent::Config {
    let mut receivers = Vec::new();
    receivers.push(Addresses::AverageAgent);
    receivers.push(Addresses::Accumalator);
    #[cfg(feature = "http")]
    receivers.push(Addresses::HttpAgent);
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
