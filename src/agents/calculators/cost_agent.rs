use std::collections::{HashMap, VecDeque};

use chrono::Datelike;
use jsy_mk_194_rs::units::{Energy, Power, kilowatt_hour, watt};
use post_haste::agent::Agent;
use rumqttc::tokio_rustls::rustls::crypto::hash::Hash;
use rust_decimal::{Decimal, prelude::FromPrimitive};
use serde::Deserialize;
use tracing::{info, warn};

use crate::{
    agents::{
        Addresses, Payloads,
        calculators::accumalator_agent::AccumulatedEnergyUpdate,
        inputs::database_reader_agent::{DatabaseReaderMessage, Topic},
    },
    database,
    postmaster::{self, Message},
};

pub type CostSubscribers = HashMap<Addresses, Vec<SubscriptionTopic>>;

#[derive(Deserialize, Debug, Clone)]
pub struct Config {
    #[serde(rename = "electricity_tariff")]
    pub tarrif: Decimal,
    #[serde(rename = "electricity_standing_charge")]
    pub standing_charge: Decimal,
    #[serde(skip)]
    pub subscribers: CostSubscribers,
}

pub struct CostAgent {
    address: Addresses,
    subscribers: CostSubscribers,
    tarrif: Decimal,
    standing_charge: Decimal,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CostMessage {
    AccumulatedCostUpdate(Decimal),
    DailyCostUpdate(Decimal),
    MonthlyCostUpdate(Decimal),
    YearlyCostUpdate(Decimal),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SubscriptionTopic {
    AccumulatedCost,
    DailyCost,
    MonthlyCost,
    YearlyCost,
}

impl Agent for CostAgent {
    type Address = Addresses;
    type Message = crate::postmaster::Message;
    type Config = Config;

    async fn create(address: Self::Address, config: Self::Config) -> Self {
        Self {
            address,
            subscribers: config.subscribers,
            tarrif: config.tarrif,
            standing_charge: config.standing_charge,
        }
    }

    async fn run(self, mut inbox: post_haste::agent::Inbox<Self::Message>) -> ! {
        loop {
            let received_message = inbox
                .recv()
                .await
                .expect("CostAgent inbox closed; agent can no longer receive updates");
            match received_message.payload {
                Payloads::AccumalatedEnergyUpdate(reading) => {
                    self.handle_accumalated_cost_update(reading).await;
                }
                Payloads::DatabaseReader(message) => {
                    self.handle_database_message(message).await;
                }
                _ => {
                    warn!("CostAgent received an unknown message");
                }
            }
        }
    }
}

impl CostAgent {
    async fn handle_database_message(&self, message: DatabaseReaderMessage) {
        match message {
            DatabaseReaderMessage::Reading(reading_type, energy) => {
                let (topic, cost_message) = match reading_type {
                    Topic::Daily => (
                        SubscriptionTopic::DailyCost,
                        CostMessage::DailyCostUpdate(
                            self.calculate_total_cost(energy, &SubscriptionTopic::DailyCost),
                        ),
                    ),
                    Topic::Monthly => (
                        SubscriptionTopic::MonthlyCost,
                        CostMessage::MonthlyCostUpdate(
                            self.calculate_total_cost(energy, &SubscriptionTopic::MonthlyCost),
                        ),
                    ),
                    Topic::Yearly => (
                        SubscriptionTopic::YearlyCost,
                        CostMessage::YearlyCostUpdate(
                            self.calculate_total_cost(energy, &SubscriptionTopic::YearlyCost),
                        ),
                    ),
                };

                for (address, topics) in &self.subscribers {
                    if topics.contains(&topic)
                        && let Err(e) = postmaster::send(
                            *address,
                            self.address,
                            Payloads::CostUpdate(cost_message.clone()),
                        )
                        .await
                    {
                        warn!(error = ?e, "Failed to send cost update");
                    }
                }
            }
            _ => {
                warn!("CostAgent received an unknown database reader message");
            }
        }
    }

    async fn handle_accumalated_cost_update(&self, update: AccumulatedEnergyUpdate) {
        let cost = self.calculate_total_cost(update.energy, &SubscriptionTopic::AccumulatedCost);
        for (address, topics) in &self.subscribers {
            if topics.contains(&SubscriptionTopic::AccumulatedCost) {
                match postmaster::send(
                    *address,
                    self.address,
                    Payloads::CostUpdate(CostMessage::AccumulatedCostUpdate(cost)),
                )
                .await
                {
                    Ok(()) => {}
                    Err(e) => {
                        warn!(error = ?e, "Failed to send accumulated cost update");
                    }
                }
            }
        }
    }
}

impl CostAgent {
    fn calculate_energy_cost(&self, energy: Energy) -> Decimal {
        self.tarrif
            * Decimal::from_f32_retain(energy.get::<kilowatt_hour>())
                .expect("This should always convert")
    }

    fn calculate_standing_charge(&self, topic: &SubscriptionTopic) -> Decimal {
        // Determine amount of days in the period for the standing charge
        let today = chrono::Utc::now().date_naive();
        let days = match topic {
            SubscriptionTopic::DailyCost | SubscriptionTopic::AccumulatedCost => 1,
            SubscriptionTopic::MonthlyCost => today.day(),
            SubscriptionTopic::YearlyCost => today.ordinal(),
        };
        self.standing_charge
            * Decimal::from_u32(days).expect("This should always convert into a Decimal")
    }

    fn calculate_total_cost(&self, energy: Energy, topic: &SubscriptionTopic) -> Decimal {
        self.calculate_energy_cost(energy) + self.calculate_standing_charge(topic)
    }
}
