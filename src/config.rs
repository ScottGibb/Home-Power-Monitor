use std::path::PathBuf;
#[cfg(all(
    any(feature = "mock-screen", feature = "ftdi-screen"),
    feature = "database"
))]
use std::sync::Arc;

#[cfg(feature = "csv")]
use crate::agents::exports::csv_exporter_agent;
#[cfg(feature = "mqtt")]
use crate::agents::exports::mqtt_exporter_agent;
#[cfg(any(feature = "mock-screen", feature = "ftdi-screen"))]
use crate::{agents::calculators::database_reader_agent, database::database_reader};
#[cfg(feature = "database")]
use crate::{agents::exports::database_exporter, database::database};

use crate::agents::{
    Addresses,
    calculators::{
        accumalator_agent,
        average_agent::{self, AverageAgent},
    },
    inputs::{
        Button,
        buttons::terminal_command_agent::{TerminalButtonConfig, TerminalCommandAgent},
        power_meter_agent,
    },
};
#[cfg(feature = "mock-screen")]
use crate::{
    agents::screen::{screen_agent, screens::mock_screen::MockScreen},
    database::database_reader::DatabaseReader,
};

use jsy_mk_194_rs::{
    types::Baudrate,
    units::{Energy, kilowatt_hour},
};
use rust_decimal::Decimal;
#[cfg(feature = "database")]
use tokio_postgres::Client;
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

#[cfg(feature = "csv")]
pub fn get_csv_exporter_config() -> csv_exporter_agent::Config {
    csv_exporter_agent::Config {
        file_path: PathBuf::from("power_readings.csv"),
    }
}

#[cfg(feature = "mqtt")]
pub fn get_mqtt_exporter_config() -> mqtt_exporter_agent::Config {
    mqtt_exporter_agent::Config {
        server_address: "192.168.0.68".to_string(),
        port: 1883,
    }
}
#[cfg(feature = "mock-screen")]
pub async fn get_screen_agent_config() -> screen_agent::Config<MockScreen> {
    let screen = MockScreen::new().await;
    screen_agent::Config { screen }
}
pub fn get_average_agent_config() -> average_agent::Config {
    let mut receivers = Vec::new();
    #[cfg(any(feature = "mock-screen", feature = "ftdi-screen"))]
    receivers.push(Addresses::Screen);
    average_agent::Config {
        capacity: 60,
        receivers,
    }
}
pub fn get_accumalator_agent_config() -> accumalator_agent::Config {
    let mut receivers = Vec::new();
    #[cfg(any(feature = "mock-screen", feature = "ftdi-screen"))]
    receivers.push(Addresses::Screen);
    #[cfg(feature = "mqtt")]
    receivers.push(Addresses::MQTT);
    accumalator_agent::Config {
        receivers,
        standing_charge: Decimal::from_f32_retain(0.4798).expect("valid standing charge"),
        starting_cost: Decimal::from_f32_retain(0.0).expect("valid starting cost"),
        starting_energy: Energy::new::<kilowatt_hour>(0.0),
        tarrif: Decimal::from_f32_retain(0.15).expect("valid tarrif"),
    }
}
#[cfg(feature = "database")]
pub fn get_database_config() -> database::Config {
    database::Config {
        ip_address: "127.0.0.1".to_string(),
        port: 5432,
        database_name: "db".to_string(),
        username: "admin".to_string(),
        password: "admin".to_string(),
    }
}

#[cfg(all(
    any(feature = "mock-screen", feature = "ftdi-screen"),
    feature = "database"
))]
pub fn get_database_reader_agent_config(
    device_id: i64,
    client: Arc<Client>,
) -> database_reader_agent::Config {
    let db_reader_config = database_reader::Config { client, device_id };
    let database_reader = DatabaseReader::new(db_reader_config);
    database_reader_agent::Config {
        database: database_reader,
    }
}
