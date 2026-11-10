use jsy_mk_194_rs::units::Energy;
use post_haste::agent::{Agent, Inbox};
use tracing::{info, warn};
use uom::si::{f32::Time, time::second};

use crate::{
    agents::{Addresses, Payloads, inputs::power_meter_agent::PowerReading},
    postmaster,
};

#[derive(Debug, Clone, PartialEq)]
pub struct AccumulatedEnergyUpdate {
    pub energy: Energy,
    pub lifetime_energy: Energy,
}
pub struct Config {
    pub receivers: Vec<Addresses>,
    pub starting_energy: Energy,
}

pub struct AccumalatorAgent {
    address: Addresses,
    receivers: Vec<Addresses>,
    daily_accumulated_energy: Energy,
    lifetime_energy: Energy,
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
            daily_accumulated_energy: config.starting_energy,
            lifetime_energy: config.starting_energy,
            last_reading_timestamp: None,
        }
    }

    async fn run(mut self, mut inbox: Inbox<Self::Message>) -> ! {
        loop {
            let received_message = inbox
                .recv()
                .await
                .expect("AccumalatorAgent inbox closed; agent can no longer receive updates");
            match received_message.payload {
                Payloads::PowerReading(reading) => {
                    self.calculate_accumulated_cost_and_energy(&reading);
                    self.send_update_to_receivers().await;

                    self.reset_accumulated_energy_for_new_day(
                        self.last_reading_timestamp,
                        reading.timestamp,
                    );
                }
                _ => {
                    warn!(payload = ?received_message.payload, "AccumlatorAgent received an unknown message");
                }
            }
        }
    }
}

impl AccumalatorAgent {
    fn calculate_accumulated_cost_and_energy(&mut self, reading: &PowerReading) {
        let now = reading.timestamp;
        let previous_timestamp = self.last_reading_timestamp;

        self.reset_accumulated_energy_for_new_day(previous_timestamp, now);

        // Time since last reading
        let previous_timestamp = previous_timestamp.unwrap_or(now);
        let delta_seconds = (now - previous_timestamp).as_seconds_f32();
        let delta_seconds = Time::new::<second>(delta_seconds);

        // Calculate energy used since last reading
        let energy_used = reading.reading.active_power * delta_seconds;
        self.daily_accumulated_energy += energy_used;
        self.lifetime_energy += energy_used;
        self.last_reading_timestamp = Some(now);
    }

    fn reset_accumulated_energy_for_new_day(
        &mut self,
        previous_timestamp: Option<chrono::DateTime<chrono::Utc>>,
        current_timestamp: chrono::DateTime<chrono::Utc>,
    ) {
        if let Some(previous_timestamp) = previous_timestamp
            && previous_timestamp.date_naive() != current_timestamp.date_naive()
        {
            self.daily_accumulated_energy = Energy::default();
            info!("Midnight update: Reset accumulated cost and energy");
        }
    }

    async fn send_update_to_receivers(&self) {
        // Now send the updated accumulated cost and energy to the configured receivers
        for receiver in &self.receivers {
            match postmaster::send(
                *receiver,
                self.address,
                Payloads::AccumalatedEnergyUpdate(AccumulatedEnergyUpdate {
                    energy: self.daily_accumulated_energy,
                    lifetime_energy: self.lifetime_energy,
                }),
            )
            .await
            {
                Ok(()) => {}
                Err(e) => {
                    warn!(error = ?e, "Failed to send accumulated update");
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use chrono::{DateTime, TimeDelta};
    use jsy_mk_194_rs::{
        types::{ChannelStatistics, PowerDirection},
        units::{Power, watt, watt_hour},
    };

    use super::{AccumalatorAgent, Addresses, PowerReading};

    #[test]
    fn accumulates_energy_using_fractional_seconds() {
        let start = DateTime::UNIX_EPOCH;
        let mut agent = AccumalatorAgent {
            address: Addresses::Accumalator,
            receivers: Vec::new(),
            daily_accumulated_energy: Default::default(),
            lifetime_energy: Default::default(),
            last_reading_timestamp: None,
        };
        let mut reading = PowerReading {
            id: 1,
            timestamp: start,
            reading: ChannelStatistics {
                voltage: Default::default(),
                current: Default::default(),
                active_power: Power::new::<watt>(3600.0),
                positive_active_energy: Default::default(),
                negative_active_energy: Default::default(),
                power_factor: 1.0,
                power_direction: PowerDirection::Positive,
            },
        };

        for elapsed_ms in [0, 999, 2100] {
            reading.timestamp = start + TimeDelta::milliseconds(elapsed_ms);
            agent.calculate_accumulated_cost_and_energy(&reading);
        }

        let daily_wh = agent.daily_accumulated_energy.get::<watt_hour>();
        let lifetime_wh = agent.lifetime_energy.get::<watt_hour>();
        assert!(
            (daily_wh - 2.1).abs() < 0.000_01,
            "daily energy was {daily_wh} Wh"
        );
        assert!(
            (lifetime_wh - 2.1).abs() < 0.000_01,
            "lifetime energy was {lifetime_wh} Wh"
        );
    }
}
