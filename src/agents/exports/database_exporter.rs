use std::sync::Arc;

use post_haste::agent::{Agent, Inbox};
use tokio_postgres::Client;

use crate::{
    agents::{Addresses, Payloads, inputs::power_meter_agent::PowerReading},
    database::queries::{INSERT_RAW_READING, UPSERT_DEVICE_BY_ID},
    postmaster,
};
use jsy_mk_194_rs::units::{ampere, volt, watt, watt_hour};
use tracing::{error, info, trace, warn};

pub struct DatabaseExporter {
    _address: Addresses,
    client: Arc<Client>,
}

pub struct Config {
    pub client: Arc<Client>,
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
        let measured_at: std::time::SystemTime = reading.timestamp.into();

        let power_direction = reading.reading.power_direction.as_ref().to_string();

        let result = self
            .client
            .execute(
                INSERT_RAW_READING,
                &[
                    &device_id,
                    &measured_at,
                    &reading.reading.voltage.get::<volt>(),
                    &reading.reading.current.get::<ampere>(),
                    &reading.reading.active_power.get::<watt>(),
                    &reading.reading.positive_active_energy.get::<watt_hour>(),
                    &reading.reading.negative_active_energy.get::<watt_hour>(),
                    &reading.reading.power_factor,
                    &power_direction,
                ],
            )
            .await;
        match result {
            Ok(rows) => trace!(rows, "DatabaseExporter inserted power reading"),
            Err(err) => error!(error = ?err, "DatabaseExporter failed to insert power reading"),
        }
    }
}
