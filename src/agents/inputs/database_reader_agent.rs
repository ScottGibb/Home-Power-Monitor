use std::{collections::HashMap, time::Duration};

use chrono::{Datelike, Month, format::Numeric::Year};
use jsy_mk_194_rs::units::Energy;
use post_haste::agent::{Agent, Inbox};
use rust_decimal::prelude::FromPrimitive;
use tokio::time::{Instant, interval};
use tracing::{error, trace, warn};

use crate::{
    agents::{Addresses, Payloads},
    database::{database_reader::DatabaseReader, types::YearMonth},
    postmaster::{self, Message},
};

pub type Subscribers = HashMap<Addresses, Vec<SubscriberConfig>>;

pub struct Config {
    pub database: DatabaseReader,
    pub subscribers: Subscribers,
}

#[derive(Debug, Clone, PartialEq)]
pub enum DatabaseReaderMessage {
    Subscribe {
        address: Addresses,
        period: Duration,
        reading: Topic,
    },
    Unsubscribe {
        address: Addresses,
    },
    Reading(Topic, Energy),
}

#[derive(Debug, Clone, PartialEq)]
pub enum Topic {
    Daily,
    Monthly,
    Yearly,
}

pub struct SubscriberConfig {
    pub period: Duration,
    pub reading: Topic,
    pub last_sent: Instant,
}

pub struct DatabaseReaderAgent {
    address: Addresses,
    database: DatabaseReader,
    subscribers: Subscribers,
}

impl Agent for DatabaseReaderAgent {
    type Address = Addresses;
    type Message = crate::postmaster::Message;
    type Config = Config;
    async fn create(address: Self::Address, config: Self::Config) -> Self {
        Self {
            address,
            database: config.database,
            subscribers: config.subscribers,
        }
    }

    async fn run(mut self, mut inbox: Inbox<Self::Message>) -> ! {
        // 2. Create a global "tick" interval (e.g., checks every 1 second)
        let mut tick_interval = interval(Duration::from_secs(1));
        loop {
            tokio::select! {
                    Some(message) = inbox.recv() => {
                        self.handle_received_message(message).await;
                    }
                    _ = tick_interval.tick() => {
                        self.handle_tick().await;

                }
            }
        }
    }
}

impl DatabaseReaderAgent {
    async fn handle_tick(&mut self) {
        let now = Instant::now();
        let due: Vec<(Addresses, Topic)> = self
            .subscribers
            .iter()
            .flat_map(|(addr, configs)| {
                configs.iter().filter_map(move |cfg| {
                    let last = cfg.last_sent;
                    if now.duration_since(last) >= cfg.period {
                        Some((*addr, cfg.reading.clone()))
                    } else {
                        None
                    }
                })
            })
            .collect();

        // Go send the message
        for (addr, reading) in due {
            let energy = match self.get_energy_reading(&reading).await {
                Ok(energy) => energy,
                Err(err) => {
                    error!(error = ?err, "DatabaseReaderAgent failed to get energy reading");
                    continue;
                }
            };
            match postmaster::send(
                addr,
                self.address,
                Payloads::DatabaseReader(DatabaseReaderMessage::Reading(reading.clone(), energy)),
            )
            .await
            {
                Ok(_) => {
                    trace!(addr = ?addr, reading = ?reading, energy = ?energy, "DatabaseReaderAgent sent energy update");
                }
                Err(err) => {
                    warn!(error = ?err, addr = ?addr, "DatabaseReaderAgent failed to send energy update")
                }
            };

            if let Some(configs) = self.subscribers.get_mut(&addr) {
                for cfg in configs.iter_mut().filter(|cfg| cfg.reading == reading) {
                    cfg.last_sent = Instant::now();
                }
            }
        }
    }

    async fn handle_received_message(&mut self, message: Message) {
        match message.payload {
            Payloads::DatabaseReader(message) => match message {
                DatabaseReaderMessage::Subscribe {
                    address,
                    period,
                    reading,
                } => {
                    self.subscribers
                        .entry(address)
                        .or_default()
                        .push(SubscriberConfig {
                            period,
                            reading,
                            last_sent: Instant::now(),
                        });
                }
                DatabaseReaderMessage::Unsubscribe { address } => {
                    self.subscribers.remove(&address);
                }
                _ => {
                    warn!(payload = ?message, "DatabaseReaderAgent received an invalid DatabaseReaderMessage")
                }
            },
            _ => {
                warn!(payload = ?message.payload, "DatabaseReaderAgent received an unknown message")
            }
        }
    }

    async fn get_energy_reading(&self, reading: &Topic) -> Result<Energy, sqlx::Error> {
        let date = chrono::Utc::now().date_naive();
        let year_month = YearMonth {
            year: date.year(),
            month: Month::from_u32(date.month()).expect("This should not fail"),
        };

        match reading {
            Topic::Daily => self.database.get_daily_energy(date).await,
            Topic::Monthly => self.database.get_monthly_energy(year_month).await,
            Topic::Yearly => self.database.get_yearly_energy(year_month.year).await,
        }
    }
}
