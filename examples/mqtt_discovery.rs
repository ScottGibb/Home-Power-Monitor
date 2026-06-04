use home_power_monitor::{
    agents::accumalator_agent::AccumalatorAgent, config::get_accumalator_agent_config, postmaster,
};
use jsy_mk_194_rs::units::kilowatt_hour;
use rust_decimal::Decimal;

#[cfg(not(feature = "mqtt"))]
fn main() {
    panic!(
        "This example requires the 'mqtt' feature to be enabled. Please run with '--features mqtt'."
    );
}

#[cfg(feature = "mqtt")]
#[tokio::main]
async fn main() {
    use home_power_monitor::agents::Addresses::Accumalator;
    use home_power_monitor::agents::accumalator_agent;
    use home_power_monitor::agents::accumalator_agent::AccumalatorAgent;
    use home_power_monitor::postmaster;

    use home_power_monitor::agents::{
        Addresses, Payloads, exports::mqtt_exporter_agent::MQTTExporterAgent,
    };
    use home_power_monitor::agents::{
        exports::mqtt_exporter_agent::{self},
        inputs::power_meter_agent::PowerReading,
    };
    use jsy_mk_194_rs::{
        types::{ChannelStatistics, PowerDirection},
        units::{ElectricCurrent, ElectricPotential, Energy, Power, ampere, volt, watt, watt_hour},
    };
    use tracing::info;

    home_power_monitor::init_tracing();

    let config = mqtt_exporter_agent::Config {
        server_address: "192.168.0.68".to_string(),
        port: 1883,
    };

    info!("Registering MQTT exporter agent with Home Assistant discovery");
    // Registering the MQTT exporter publishes Home Assistant discovery config.
    postmaster::register_agent!(MQTT, MQTTExporterAgent, config).unwrap();

    // Energy Accumulator Agent is responsible for calculating total energy used and cost based on power readings and tariff information. It sends updates to the screen and MQTT exporter.
    postmaster::register_agent!(
        Accumalator,
        AccumalatorAgent,
        accumalator_agent::Config {
            receivers: vec![Addresses::MQTT],
            standing_charge: Decimal::from_f32_retain(0.00).expect("valid standing charge"),
            tarrif: Decimal::from_f32_retain(0.15).expect("valid tarrif"),
            starting_cost: Decimal::from_f32_retain(0.0).expect("valid starting cost"),
            starting_energy: Energy::new::<kilowatt_hour>(0.0),
        }
    )
    .unwrap();
    let mut watts: f32 = 0.0;
    loop {
        tokio::time::sleep(std::time::Duration::from_secs(5)).await;
        info!(watts = watts, "Generating mock power reading");
        let record = PowerReading {
            timestamp: chrono::Utc::now(),
            reading: ChannelStatistics {
                voltage: ElectricPotential::new::<volt>(230.0),
                current: ElectricCurrent::new::<ampere>(0.0),
                active_power: Power::new::<watt>(watts),
                positive_active_energy: Energy::new::<watt_hour>(0.0),
                negative_active_energy: Energy::new::<watt_hour>(0.0),
                power_factor: 1.0,
                power_direction: PowerDirection::Positive,
            },
        };

        postmaster::send(
            Addresses::MQTT,
            Addresses::Core,
            Payloads::PowerReading(record.clone()),
        )
        .await
        .unwrap();

        postmaster::send(
            Addresses::Accumalator,
            Addresses::Core,
            Payloads::PowerReading(record),
        )
        .await
        .unwrap();

        info!(watts = watts, "Published power reading to MQTT");
        watts += 1.0;
    }
}
