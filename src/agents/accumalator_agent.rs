use std::collections::VecDeque;

use jsy_mk_194_rs::units::{Energy, Power, kilowatt, kilowatt_hour, watt, watt_hour};
use post_haste::agent::{Agent, Inbox};
use rust_decimal::{Decimal, prelude::FromPrimitive};
use tracing::warn;
use uom::si::{
    f32::Time,
    time::{hour, second},
};

use crate::{
    agents::{Addresses, Payloads},
    postmaster,
};

#[derive(Debug, Clone, PartialEq)]
pub struct AccumulatedEnergyUpdate {
    pub cost: Decimal,
    pub energy: Energy,
}
pub struct Config {
    pub receivers: Vec<Addresses>,
    pub tarrif: Decimal,
    pub standing_charge: Decimal,
    pub starting_cost: Decimal,
    pub starting_energy: Energy,
}

pub struct AccumalatorAgent {
    address: Addresses,
    receivers: Vec<Addresses>,
    accumulated_cost: Decimal,
    accumulated_energy: Energy,
    tarrif: Decimal,
    last_reading_timestamp: Option<chrono::DateTime<chrono::Utc>>,
}

impl Agent for AccumalatorAgent {
    type Address = Addresses;
    type Message = crate::postmaster::Message;
    type Config = Config;

    async fn create(address: Self::Address, config: Self::Config) -> Self {
        Self {
            address,
            receivers: config.receivers,
            accumulated_cost: config.starting_cost,
            accumulated_energy: config.starting_energy,
            tarrif: config.tarrif,
            last_reading_timestamp: None,
        }
    }

    async fn run(mut self, mut inbox: Inbox<Self::Message>) -> ! {
        loop {
            let received_message = inbox.recv().await.unwrap();
            match received_message.payload {
                Payloads::PowerReading(reading) => {
                    // Time since last reading
                    let now = reading.timestamp;
                    let previous_timestamp = self.last_reading_timestamp.unwrap_or(now);
                    let delta_seconds = (now - previous_timestamp).num_seconds() as f32;
                    let delta_seconds = Time::new::<second>(delta_seconds);

                    self.last_reading_timestamp = Some(now);

                    // Calculate energy used since last reading
                    let energy_used = reading.reading.active_power * delta_seconds;
                    self.accumulated_energy += energy_used;

                    // Calculate cost since last reading
                    let energy_kwh = energy_used.get::<kilowatt_hour>();
                    let energy_kwh = Decimal::from_f32(energy_kwh).expect("valid kWh");
                    let cost_used = energy_kwh * self.tarrif;
                    self.accumulated_cost += cost_used;

                    // Now send the updated accumulated cost and energy to the configured receivers
                    for receiver in &self.receivers {
                        match postmaster::send(
                            *receiver,
                            self.address,
                            Payloads::AccumalatedEnergyUpdate(AccumulatedEnergyUpdate {
                                cost: self.accumulated_cost,
                                energy: self.accumulated_energy,
                            }),
                        )
                        .await
                        {
                            Ok(_) => {}
                            Err(e) => {
                                warn!(error = ?e, "Failed to send accumulated update");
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
