use std::time::Duration;

use post_haste::agent::{Agent, Inbox};
use serde_with::DurationSeconds;
use serde_with::serde_as;

use crate::{
    agents::{Addresses, Payloads},
    postmaster,
};
use chrono::{DateTime, Utc};
use jsy_mk_194_rs::jsy_mk_194g::JsyMk194g;
use jsy_mk_194_rs::types::Baudrate;
use jsy_mk_194_rs::types::Channel;
use jsy_mk_194_rs::types::ChannelStatistics;
use tokio_serial::{SerialPortBuilderExt, SerialStream};
use tracing::{error, info, warn};
pub struct PowerMeterAgent {
    address: Addresses,
    power_meter: JsyMk194g<SerialStream>,
    id: i64,
    receivers: Vec<Addresses>,
    period: Duration,
}

#[serde_as]
#[derive(serde::Deserialize, Debug, Clone, PartialEq)]
pub struct Config {
    #[serde(rename = "power_meter_serial_port")]
    pub serial_port: String,
    #[serde(rename = "power_meter_baud_rate")]
    pub baud_rate: Baudrate,
    #[serde_as(as = "DurationSeconds<String>")]
    #[serde(rename = "power_meter_period_seconds")]
    pub period: Duration,
    #[serde(skip)]
    pub receivers: Vec<Addresses>,
    #[serde(rename = "power_meter_id")]
    pub id: i64,
}
#[derive(Debug, Clone, PartialEq)]
pub struct PowerReading {
    pub id: i64,
    pub timestamp: DateTime<Utc>,
    pub reading: ChannelStatistics,
}
impl Agent for PowerMeterAgent {
    type Address = Addresses;
    type Message = postmaster::Message;
    type Config = Config;

    async fn create(address: Self::Address, config: Self::Config) -> Self {
        let port = tokio_serial::new(&config.serial_port, u32::from(config.baud_rate.clone()))
            .timeout(Duration::from_secs(1))
            .open_native_async()
            .expect(&format!(
                "Failed to open serial port: {}",
                config.serial_port
            ));
        info!(
            "Opened serial port: {} at baud rate: {:?}",
            config.serial_port, config.baud_rate
        );
        info!("Creating JsyMk194g instance");
        let power_meter = JsyMk194g::new_default(port)
            .await
            .expect("Failed to create JsyMk194g instance");
        info!("Successfully created JsyMk194g instance");
        Self {
            address,
            power_meter,
            receivers: config.receivers,
            period: config.period,
            id: config.id,
        }
    }

    async fn run(mut self, mut inbox: Inbox<Self::Message>) -> ! {
        let mut ticker = tokio::time::interval(self.period);

        loop {
            tokio::select! {
                _ = ticker.tick() => {
                    match self.power_meter.get_channel(Channel::Two).await {
                        Ok(reading) => {
                            let message = Payloads::PowerReading(PowerReading {
                                id: self.id,
                                timestamp: Utc::now(),
                                reading,
                            });
                            for receiver in &self.receivers {
                                if let Err(err) = postmaster::send( *receiver,self.address, message.clone()).await {
                                    error!(error = ?err, "PowerMeterAgent failed to send reading");
                                }
                            }
                        }
                        Err(err) => {
                            error!(error = ?err, "PowerMeterAgent failed to read meter");
                        }
                    }
                }
                received_message = inbox.recv() => {
                    match received_message {
                        Some(message) => {
                            warn!(payload = ?message.payload, "PowerMeterAgent received an unknown message");
                        }
                        None => {
                            info!("PowerMeterAgent inbox closed");
                        }
                    }
                }
            }
        }
    }
}
