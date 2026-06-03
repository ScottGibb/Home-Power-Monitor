use std::path::PathBuf;

#[cfg(feature = "csv")]
use crate::agents::exports::csv_exporter_agent;
#[cfg(feature = "database")]
use crate::agents::exports::database_agent;
#[cfg(feature = "mqtt")]
use crate::agents::exports::mqtt_exporter_agent;

use crate::agents::{
    Addresses, average_agent,
    inputs::{
        Button,
        buttons::terminal_command_agent::{TerminalButtonConfig, TerminalCommandAgent},
        power_meter_agent,
    },
};
#[cfg(feature = "mock-screen")]
use crate::{
    agents::screen::{screen_agent, screens::mock_screen::MockScreen},
    database::Database,
};

use jsy_mk_194_rs::types::Baudrate;
use tracing::info;

pub fn get_terminal_button_configs() -> TerminalButtonConfig {
    let mut key_map = TerminalButtonConfig::new();
    key_map.insert("a".to_string(), Button::NextScreen);
    key_map.insert("b".to_string(), Button::PreviousScreen);
    key_map
}

pub fn get_power_meter_config() -> power_meter_agent::Config {
    let mut receivers = Vec::new();
    receivers.push(Addresses::AverageAgent);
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
    }
}

#[cfg(feature = "csv")]
pub fn get_csv_exporter_config() -> csv_exporter_agent::Config {
    csv_exporter_agent::Config {
        file_path: PathBuf::from("power_readings.csv"),
    }
}

#[cfg(feature = "mqtt")]
pub fn get_mqtt_exporter_config() -> mqtt_exporter_agent::Config {
    mqtt_exporter_agent::Config {
        server_address: "127.0.0.1".to_string(),
        port: 1883,
    }
}
#[cfg(feature = "mock-screen")]
pub async fn get_screen_agent_config() -> screen_agent::Config<MockScreen> {
    let screen = MockScreen::new().await;
    screen_agent::Config {
        screen,
        database: Database {},
    }
}
pub fn get_average_agent_config() -> average_agent::Config {
    let mut receivers = Vec::new();
    receivers.push(Addresses::Screen);
    average_agent::Config {
        capacity: 60,
        receivers,
    }
}

#[cfg(feature = "database")]
pub fn get_database_agent_config() -> database_agent::Config {
    database_agent::Config {}
}
