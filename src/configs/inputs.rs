use std::time::Duration;

use jsy_mk_194_rs::types::Baudrate;
use rpi_pal::gpio::InputPin;

use crate::agents::{
    Addresses,
    inputs::{
        Button,
        buttons::{gpio_buttons, terminal_command_agent::TerminalButtonConfig},
        power_meter_agent,
    },
};

pub fn get_terminal_button_configs() -> TerminalButtonConfig {
    let mut key_map = TerminalButtonConfig::new();
    key_map.insert("a".to_string(), Button::NextScreen);
    key_map.insert("b".to_string(), Button::PreviousScreen);
    key_map
}

pub fn get_gpio_button_configs() -> Vec<gpio_buttons::Config> {
    vec![
        gpio_buttons::Config {
            button: Button::NextScreen,
            button_pin: 23,
            subscribers: vec![Addresses::Screen],
            debounce: Duration::from_millis(50),
        },
        gpio_buttons::Config {
            button: Button::PreviousScreen,
            button_pin: 24,
            subscribers: vec![Addresses::Screen],
            debounce: Duration::from_millis(50),
        },
        // gpio_buttons::Config {
        //     button: Button::PreviousScreen,
        //     button_pin: 25,
        //     subscribers: vec![Addresses::Screen],
        //     debounce: Duration::from_millis(50),
        // },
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
    receivers.push(Addresses::Screen);
    #[cfg(feature = "ftdi-screen")]
    receivers.push(Addresses::Screen);
    #[cfg(feature = "database")]
    receivers.push(Addresses::Database);
    power_meter_agent::Config {
        serial_port: "/dev/tty.usbserial-0001".to_string(),
        baud_rate: Baudrate::default(),
        period: std::time::Duration::from_secs(1),
        receivers,
        id: 1,
    }
}
