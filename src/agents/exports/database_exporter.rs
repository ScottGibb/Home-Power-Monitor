use std::sync::Arc;

use post_haste::agent::{Agent, Inbox};

use crate::{
    agents::{Addresses, Payloads, inputs::power_meter_agent::PowerReading},
    database::database_initialiser::DataBaseClient,
    postmaster,
};
use jsy_mk_194_rs::units::{ampere, volt, watt, watt_hour};
use tracing::{error, info, trace, warn};

pub struct DatabaseExporter {
    _address: Addresses,
    client: DataBaseClient,
}

pub struct Config {
    pub client: DataBaseClient,
}

impl Agent for DatabaseExporter {
    type Address = Addresses;
    type Message = postmaster::Message;
    type Config = Config;

    async fn create(address: Self::Address, config: Self::Config) -> Self {
        Self {
            _address: address,
            client: config.client,
        }
    }

    async fn run(self, mut inbox: Inbox<Self::Message>) -> ! {
        loop {
            let received_message = inbox
                .recv()
                .await
                .expect("DatabaseExporter inbox closed; agent can no longer receive updates");
            match &received_message.payload {
                Payloads::PowerReading(reading) => {
                    self.handle_raw_power_reading(reading).await;
                }
                _ => {
                    warn!("DatabaseAgent received unsupported message type");
                }
            }
        }
    }
}
impl DatabaseExporter {
    async fn handle_raw_power_reading(&self, reading: &PowerReading) {
        let device_id = reading.id;
        let power_direction = reading.reading.power_direction.as_ref().to_string();
        let measured_at = reading.timestamp;
        let voltage = reading.reading.voltage.get::<volt>();
        let current = reading.reading.current.get::<ampere>();
        let active_power = reading.reading.active_power.get::<watt>();
        let positive_active_energy = reading.reading.positive_active_energy.get::<watt_hour>();
        let negative_active_energy = reading.reading.negative_active_energy.get::<watt_hour>();

        let result = sqlx::query_file!(
            "./src/queries/insert_raw_reading.sql",
            device_id,
            measured_at,
            voltage,
            current,
            active_power,
            positive_active_energy,
            negative_active_energy,
            reading.reading.power_factor,
            power_direction
        )
        .execute(&self.client)
        .await;

        match result {
            Ok(pg_result) => {
                trace!(
                    rows = pg_result.rows_affected(),
                    "DatabaseExporter inserted power reading"
                );
            }
            Err(err) => {
                error!(error = ?err, "DatabaseExporter failed to insert power reading");
            }
        }
    }
}
