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

#[must_use]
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

    let subscribers = vec![
        #[cfg(feature = "pi-screen")]
        Addresses::PiScreen,
        #[cfg(feature = "ftdi-screen")]
        Addresses::FtdiScreen,
        #[cfg(feature = "mock-screen")]
        Addresses::MockScreen,
        #[cfg(feature = "pir")]
        Addresses::ScreenWatchDog,
    ];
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
            subscribers: {
                let mut receivers = subscribers.clone();
                #[cfg(all(feature = "presence", feature = "mqtt"))]
                receivers.push(Addresses::MQTT);
                receivers
            },
            debounce: Duration::from_millis(config.button_debounce_milliseconds),
        },
    ]
}

#[must_use]
pub fn get_power_meter_config() -> power_meter_agent::Config {
    let receivers = vec![
        Addresses::AverageAgent,
        Addresses::Accumalator,
        #[cfg(feature = "http")]
        Addresses::HttpAgent,
        #[cfg(feature = "csv")]
        Addresses::CSV,
        #[cfg(feature = "mqtt")]
        Addresses::MQTT,
        #[cfg(feature = "mock-screen")]
        Addresses::MockScreen,
        #[cfg(feature = "ftdi-screen")]
        Addresses::FtdiScreen,
        #[cfg(feature = "pi-screen")]
        Addresses::PiScreen,
        #[cfg(feature = "database")]
        Addresses::Database,
    ];

    let mut config = envy::from_env::<power_meter_agent::Config>()
        .expect("Failed to parse power meter config from environment");
    config.receivers = receivers;
    config
}
