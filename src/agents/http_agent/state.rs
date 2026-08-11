//! Maintains the latest values needed by the HTTP API.

use std::sync::Arc;

use jsy_mk_194_rs::units::Power;
use post_haste::agent::{Agent, Inbox};
use tokio::sync::RwLock;
use tracing::warn;

use crate::{
    agents::{
        Addresses, Payloads,
        calculators::{accumalator_agent::AccumulatedEnergyUpdate, cost_agent::CostMessage},
        inputs::power_meter_agent::PowerReading,
        screen::screen_message::ScreenMessage,
    },
    postmaster,
};

/// Shareable state supplied to the Axum router when the HTTP server is added.
#[derive(Clone, Default)]
pub struct HttpState {
    snapshot: Arc<RwLock<HttpSnapshot>>,
}

impl HttpState {
    pub async fn snapshot(&self) -> HttpSnapshot {
        self.snapshot.read().await.clone()
    }
}

/// The most recent values received from the monitor's agents.
#[derive(Clone, Default)]
pub struct HttpSnapshot {
    pub instant_power: Option<PowerReading>,
    pub average_power: Option<Power>,
    pub energy_today: Option<AccumulatedEnergyUpdate>,
    pub cost_today: Option<rust_decimal::Decimal>,
    pub display: Option<ScreenMessage>,
}

pub struct Config {
    pub state: HttpState,
}

pub struct HttpStateAgent {
    state: HttpState,
}

impl Agent for HttpStateAgent {
    type Address = Addresses;
    type Message = postmaster::Message;
    type Config = Config;

    async fn create(_address: Self::Address, config: Self::Config) -> Self {
        Self {
            state: config.state,
        }
    }

    async fn run(self, mut inbox: Inbox<Self::Message>) -> ! {
        loop {
            let message = inbox
                .recv()
                .await
                .expect("HttpStateAgent inbox closed; agent can no longer receive updates");

            let mut snapshot = self.state.snapshot.write().await;
            match message.payload {
                Payloads::PowerReading(reading) => snapshot.instant_power = Some(reading),
                Payloads::AveragePowerUpdate(power) => snapshot.average_power = Some(power),
                Payloads::AccumalatedEnergyUpdate(energy) => snapshot.energy_today = Some(energy),
                Payloads::CostUpdate(
                    CostMessage::AccumulatedCostUpdate(cost) | CostMessage::DailyCostUpdate(cost),
                ) => {
                    snapshot.cost_today = Some(cost);
                }
                Payloads::ScreenUpdate(display) => snapshot.display = Some(display),
                payload => warn!(?payload, "HttpStateAgent received an unexpected message"),
            }
        }
    }
}
