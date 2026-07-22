#![allow(clippy::vec_init_then_push)]
use std::collections::HashMap;

use jsy_mk_194_rs::units::{Energy, kilowatt_hour};
use rust_decimal::Decimal;

use crate::agents::{
    Addresses,
    calculators::{
        accumalator_agent, average_agent,
        cost_agent::{self, CostSubscribers, SubscriptionTopic},
    },
};

pub fn get_average_agent_config() -> average_agent::Config {
    let mut receivers = Vec::new();
    #[cfg(feature = "http")]
    receivers.push(Addresses::HttpAgent);
    #[cfg(feature = "mock-screen")]
    receivers.push(Addresses::MockScreen);
    #[cfg(feature = "ftdi-screen")]
    receivers.push(Addresses::FtdiScreen);
    #[cfg(feature = "pi-screen")]
    receivers.push(Addresses::PiScreen);
    let mut average_agent_config = envy::from_env::<average_agent::Config>()
        .expect("Failed to parse runtime average calculator capacity from environment");
    average_agent_config.receivers = receivers;
    average_agent_config
}
pub fn get_accumalator_agent_config() -> accumalator_agent::Config {
    let mut receivers = Vec::new();
    #[cfg(feature = "http")]
    receivers.push(Addresses::HttpAgent);
    receivers.push(Addresses::CostAgent);
    #[cfg(feature = "mock-screen")]
    receivers.push(Addresses::MockScreen);
    #[cfg(feature = "ftdi-screen")]
    receivers.push(Addresses::FtdiScreen);
    #[cfg(feature = "pi-screen")]
    receivers.push(Addresses::PiScreen);
    #[cfg(feature = "mqtt")]
    receivers.push(Addresses::MQTT);
    accumalator_agent::Config {
        receivers,
        starting_energy: Energy::new::<kilowatt_hour>(0.0),
    }
}

pub fn get_cost_agent_config() -> cost_agent::Config {
    let mut subscribers: CostSubscribers = HashMap::new();

    #[cfg(feature = "http")]
    subscribers.insert(
        Addresses::HttpAgent,
        vec![SubscriptionTopic::AccumulatedCost],
    );

    #[cfg(feature = "mock-screen")]
    subscribers.insert(
        Addresses::MockScreen,
        vec![
            SubscriptionTopic::AccumulatedCost,
            SubscriptionTopic::DailyCost,
            SubscriptionTopic::MonthlyCost,
            SubscriptionTopic::YearlyCost,
        ],
    );
    #[cfg(feature = "ftdi-screen")]
    subscribers.insert(
        Addresses::FtdiScreen,
        vec![
            SubscriptionTopic::AccumulatedCost,
            SubscriptionTopic::DailyCost,
            SubscriptionTopic::MonthlyCost,
            SubscriptionTopic::YearlyCost,
        ],
    );
    #[cfg(feature = "pi-screen")]
    subscribers.insert(
        Addresses::PiScreen,
        vec![
            SubscriptionTopic::AccumulatedCost,
            SubscriptionTopic::DailyCost,
            SubscriptionTopic::MonthlyCost,
            SubscriptionTopic::YearlyCost,
        ],
    );

    let mut cost_agent_config = envy::from_env::<cost_agent::Config>()
        .expect("Failed to parse runtime electricity costs from environment");

    cost_agent_config.subscribers = subscribers;
    cost_agent_config
}
