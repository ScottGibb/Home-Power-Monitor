#[cfg(feature = "csv")]
use std::path::PathBuf;
#[cfg(all(
    any(feature = "mock-screen", feature = "ftdi-screen"),
    feature = "database"
))]
use std::{collections::HashMap, sync::Arc, time::Duration};

#[cfg(all(
    any(feature = "mock-screen", feature = "ftdi-screen"),
    feature = "database"
))]
use tokio::time::Instant;
#[cfg(all(
    any(feature = "mock-screen", feature = "ftdi-screen"),
    feature = "database"
))]
use tokio_postgres::Client;

#[cfg(feature = "csv")]
use crate::agents::exports::csv_exporter_agent;
#[cfg(feature = "mqtt")]
use crate::agents::exports::mqtt_exporter_agent;
#[cfg(feature = "database")]
use crate::database::database_initialiser;
#[cfg(all(
    any(feature = "mock-screen", feature = "ftdi-screen"),
    feature = "database"
))]
use crate::{
    agents::{
        Addresses,
        inputs::database_reader_agent::{self, Topic},
    },
    database::database_reader::{self, DatabaseReader},
};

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

#[cfg(feature = "database")]
pub fn get_database_config() -> database_initialiser::Config {
    database_initialiser::Config {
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
    let mut subscribers = HashMap::new();
    subscribers.insert(
        Addresses::Screen,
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
