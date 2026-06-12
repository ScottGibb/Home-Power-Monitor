#![allow(clippy::vec_init_then_push)]
use std::collections::HashMap;

use jsy_mk_194_rs::units::{Energy, kilowatt_hour};
use rust_decimal::Decimal;

#[cfg(any(feature = "mock-screen", feature = "ftdi-screen"))]
use crate::agents::Addresses;
use crate::agents::calculators::{
    accumalator_agent, average_agent,
    cost_agent::{self, CostSubscribers, SubscriptionTopic},
};

pub fn get_average_agent_config() -> average_agent::Config {
    let mut receivers = Vec::new();
    #[cfg(any(feature = "mock-screen", feature = "ftdi-screen"))]
    receivers.push(Addresses::Screen);
    average_agent::Config {
        capacity: 60,
        receivers,
    }
}
pub fn get_accumalator_agent_config() -> accumalator_agent::Config {
    let mut receivers = Vec::new();
    receivers.push(Addresses::CostAgent);
    #[cfg(any(feature = "mock-screen", feature = "ftdi-screen"))]
    receivers.push(Addresses::Screen);
    #[cfg(feature = "mqtt")]
    receivers.push(Addresses::MQTT);
    accumalator_agent::Config {
        receivers,
        starting_energy: Energy::new::<kilowatt_hour>(0.0),
    }
}

pub fn get_cost_agent_config() -> cost_agent::Config {
    let mut subscribers: CostSubscribers = HashMap::new();

    subscribers.insert(
        Addresses::Screen,
        vec![
            SubscriptionTopic::AccumulatedCost,
            SubscriptionTopic::DailyCost,
            SubscriptionTopic::MonthlyCost,
            SubscriptionTopic::YearlyCost,
        ],
    );
    cost_agent::Config {
        tarrif: Decimal::from_f32_retain(0.2586).unwrap(),
        standing_charge: Decimal::from_f32_retain(0.4798).unwrap(),
        subscribers,
    }
}
