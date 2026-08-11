use home_power_monitor::{
    agents::{
        Addresses,
        exports::database_exporter::{self, DatabaseExporter},
        inputs::mock_power_meter_agent::MockPowerMeterAgent,
    },
    database::database_initialiser::initialise_database,
};
use home_power_monitor::{
    agents::{inputs::power_meter_agent, postmaster},
    database::database_initialiser,
};
use jsy_mk_194_rs::types::Baudrate;
use tracing::info;

#[tokio::main]
async fn main() {
    let config = database_initialiser::Config {
        ip_address: "127.0.0.1".to_string(),
        port: 5432,
        database_name: "db".to_string(),
        username: "admin".to_string(),
        password: "admin".to_string(),
        device_id: 99,
        device_name: "Example Meter".to_string(),
        device_location: "Example Location".to_string(),
    };
    home_power_monitor::init_tracing();
    let device_id = config.device_id.clone();
    let client = initialise_database(config).await.unwrap();

    postmaster::register_agent!(
        Database,
        DatabaseExporter,
        database_exporter::Config { client }
    )
    .expect("database exporter registration should succeed");

    let mut meter_config = power_meter_agent::Config {
        serial_port: "example_port".to_string(),
        baud_rate: Baudrate::_1200,
        period: std::time::Duration::from_secs(1),
        receivers: vec![Addresses::Database],
        id: device_id,
    };
    meter_config.receivers = vec![Addresses::Database];

    postmaster::register_agent!(PowerMeter, MockPowerMeterAgent, meter_config)
        .expect("mock power meter registration should succeed");

    info!("Mock power meter -> database exporter example is running. Press Ctrl+C to stop.");
    tokio::signal::ctrl_c()
        .await
        .expect("ctrl+c handler should work");
}
