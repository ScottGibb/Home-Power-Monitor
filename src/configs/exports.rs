use std::path::PathBuf;

use std::{collections::HashMap, sync::Arc, time::Duration};

use tokio::time::Instant;

use crate::agents::exports::csv_exporter_agent;
use crate::agents::exports::mqtt_exporter_agent;
use crate::database::database_initialiser::{self, DataBaseClient};

use crate::{
    agents::{
        Addresses,
        inputs::database_reader_agent::{self, Topic},
    },
    database::database_reader::{self, DatabaseReader},
};

#[must_use]
pub fn get_csv_exporter_config() -> csv_exporter_agent::Config {
    envy::from_env::<csv_exporter_agent::Config>()
        .expect("Failed to parse CSV exporter config from environment")
}

#[must_use]
pub fn get_mqtt_exporter_config() -> mqtt_exporter_agent::Config {
    envy::from_env::<mqtt_exporter_agent::Config>()
        .expect("Failed to parse MQTT exporter config from environment")
}

#[must_use]
pub fn get_database_config() -> database_initialiser::Config {
    envy::from_env::<database_initialiser::Config>()
        .expect("Failed to parse database config from environment")
}

#[must_use]
pub fn get_database_reader_agent_config(
    device_id: i64,
    client: DataBaseClient,
) -> database_reader_agent::Config {
    let db_reader_config = database_reader::Config { client, device_id };
    let database_reader = DatabaseReader::new(db_reader_config);
    let mut subscribers = HashMap::new();
    #[cfg(feature = "ftdi-screen")]
    subscribers.insert(
        Addresses::FtdiScreen,
        vec![
            database_reader_agent::SubscriberConfig {
                period: Duration::from_secs(1),
                reading: Topic::Monthly,
                last_sent: Instant::now(),
            },
            database_reader_agent::SubscriberConfig {
                period: Duration::from_secs(1),
                reading: Topic::Yearly,
                last_sent: Instant::now(),
            },
        ],
    );
    #[cfg(feature = "mock-screen")]
    subscribers.insert(
        Addresses::MockScreen,
        vec![
            database_reader_agent::SubscriberConfig {
                period: Duration::from_secs(1),
                reading: Topic::Monthly,
                last_sent: Instant::now(),
            },
            database_reader_agent::SubscriberConfig {
                period: Duration::from_secs(1),
                reading: Topic::Yearly,
                last_sent: Instant::now(),
            },
        ],
    );
    #[cfg(feature = "pi-screen")]
    subscribers.insert(
        Addresses::PiScreen,
        vec![
            database_reader_agent::SubscriberConfig {
                period: Duration::from_secs(1),
                reading: Topic::Monthly,
                last_sent: Instant::now(),
            },
            database_reader_agent::SubscriberConfig {
                period: Duration::from_secs(1),
                reading: Topic::Yearly,
                last_sent: Instant::now(),
            },
        ],
    );
    subscribers.insert(
        Addresses::CostAgent,
        vec![
            database_reader_agent::SubscriberConfig {
                period: Duration::from_secs(1),
                reading: Topic::Monthly,
                last_sent: Instant::now(),
            },
            database_reader_agent::SubscriberConfig {
                period: Duration::from_secs(1),
                reading: Topic::Yearly,
                last_sent: Instant::now(),
            },
        ],
    );

    database_reader_agent::Config {
        database: database_reader,
        subscribers,
    }
}
