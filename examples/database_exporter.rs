use std::sync::Arc;

use home_power_monitor::{
    agents::{inputs::power_meter_agent, postmaster},
    database::database_initialiser,
};
use jsy_mk_194_rs::types::Baudrate;

#[tokio::main]
async fn main() {
    use home_power_monitor::{
        agents::{
            Addresses,
            exports::database_exporter::{self, DatabaseExporter},
            inputs::mock_power_meter_agent::MockPowerMeterAgent,
        },
        database::database_initialiser::{initialise_database, upsert_device},
    };
    use tracing::info;
    let config = database_initialiser::Config {
        ip_address: "127.0.0.1".to_string(),
        port: 5432,
        database_name: "db".to_string(),
        username: "admin".to_string(),
        password: "admin".to_string(),
    };
    home_power_monitor::init_tracing();
    let client = Arc::new(
        initialise_database(config)
            .await
            .expect("database init should succeed"),
    );

    // Seed the device so inserts into raw_readings(device_id) satisfy the FK.
    upsert_device(&client, 1, "Example meter".to_string())
        .await
        .expect("device upsert should succeed");

    postmaster::register_agent!(
        Database,
        DatabaseExporter,
        database_exporter::Config {
            client: Arc::clone(&client)
        }
    )
    .expect("database exporter registration should succeed");

    let mut meter_config = power_meter_agent::Config {
        serial_port: "example_port".to_string(),
        baud_rate: Baudrate::_1200,
        period: std::time::Duration::from_secs(1),
        receivers: vec![Addresses::Database],
        id: 1,
    };
    meter_config.receivers = vec![Addresses::Database];

    postmaster::register_agent!(PowerMeter, MockPowerMeterAgent, meter_config)
        .expect("mock power meter registration should succeed");

    info!("Mock power meter -> database exporter example is running. Press Ctrl+C to stop.");
    tokio::signal::ctrl_c()
        .await
        .expect("ctrl+c handler should work");
}
