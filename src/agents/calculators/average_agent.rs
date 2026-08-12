use std::collections::VecDeque;

use jsy_mk_194_rs::units::{Power, watt};
use post_haste::agent::Agent;
use tracing::warn;

use crate::{
    agents::{Addresses, Payloads},
    postmaster,
};

#[derive(serde::Deserialize)]
pub struct Config {
    #[serde(rename = "average_calculator_capacity")]
    pub capacity: usize,
    #[serde(skip)]
    pub receivers: Vec<Addresses>,
}

pub struct AverageAgent {
    address: Addresses,
    raw_power_readings: VecDeque<Power>,
    average_power: Power,
    receivers: Vec<Addresses>,
}

impl Agent for AverageAgent {
    type Address = Addresses;
    type Message = crate::postmaster::Message;
    type Config = Config;

    async fn create(address: Self::Address, config: Self::Config) -> Self {
        Self {
            address,
            raw_power_readings: VecDeque::with_capacity(config.capacity),
            average_power: Power::default(),
            receivers: config.receivers,
        }
    }

    async fn run(mut self, mut inbox: post_haste::agent::Inbox<Self::Message>) -> ! {
        loop {
            let received_message = inbox
                .recv()
                .await
                .expect("AverageAgent inbox closed; agent can no longer receive updates");
            match received_message.payload {
                Payloads::PowerReading(reading) => {
                    self.raw_power_readings
                        .push_back(reading.reading.active_power);
                    if self.raw_power_readings.len() > self.raw_power_readings.capacity() {
                        self.raw_power_readings.pop_front();
                    }
                    // Calculate the average power
                    let sum: Power = self.raw_power_readings.iter().copied().sum();

                    #[allow(clippy::cast_precision_loss)]
                    let average_power = sum / (self.raw_power_readings.len() as f32);
                    self.average_power = average_power;
                    // Now send the average power update to the configured receivers
                    for receiver in &self.receivers {
                        match postmaster::send(
                            *receiver,
                            self.address,
                            Payloads::AveragePowerUpdate(self.average_power),
                        )
                        .await
                        {
                            Ok(()) => {}
                            Err(e) => {
                                warn!(error = ?e, "Failed to send average power update");
                            }
                        }
                    }
                }
                _ => {
                    warn!(payload = ?received_message.payload, "AverageAgent received an unknown message");
                }
            }
        }
    }
}
