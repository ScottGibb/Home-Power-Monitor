#![allow(clippy::vec_init_then_push)]

mod calculators;
pub use calculators::*;
mod exports;
pub use exports::*;
mod inputs;
pub use inputs::*;
mod screen;
use jsy_mk_194_rs::types::Baudrate;
pub use screen::*;

use crate::agents::{Addresses, inputs::power_meter_agent};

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
