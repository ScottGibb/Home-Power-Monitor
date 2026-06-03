use std::path::PathBuf;

use post_haste::agent::{Agent, Inbox};

use crate::{
    agents::{Addresses, Payloads, inputs::power_meter_agent::PowerReading},
    postmaster,
};
use csv_async::AsyncWriter;
use jsy_mk_194_rs::units::{ampere, volt, watt};
use tracing::{error, info, trace, warn};

pub struct DatabaseAgent {
    _address: Addresses,
}

pub struct Config {}

impl Agent for DatabaseAgent {
    type Address = Addresses;
    type Message = postmaster::Message;
    type Config = Config;

    async fn create(address: Self::Address, _config: Self::Config) -> Self {
        Self { _address: address }
    }

    async fn run(self, mut inbox: Inbox<Self::Message>) -> ! {
        loop {
            let received_message = inbox.recv().await.unwrap();
            match &received_message.payload {
                Payloads::PowerReading(reading) => {
                    // Here you would implement the logic to store the reading in your database.
                    // For demonstration, we'll just log it.
                    info!(
                        "Received power reading: voltage={} V, current={} A, active_power={} W, power_factor={}, power_direction={:?}",
                        reading.reading.voltage.get::<volt>(),
                        reading.reading.current.get::<ampere>(),
                        reading.reading.active_power.get::<watt>(),
                        reading.reading.power_factor,
                        reading.reading.power_direction
                    );
                }
                _ => {
                    warn!("DatabaseAgent received unsupported message type");
                }
            }
        }
    }
}
