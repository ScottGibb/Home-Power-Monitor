use std::{collections::HashMap, time::Duration};

use embedded_hal::i2c::NoAcknowledgeSource::Address;
use post_haste::agent::{Agent, Inbox};
use rumqttc::tokio_rustls::rustls::crypto::hash::Hash;
use tokio::task::JoinHandle;
use tracing::{info, trace, warn};

use crate::agents::{Addresses, Payloads, postmaster};

#[derive(Debug, Clone, PartialEq)]
pub enum TimerMessage {
    Start {
        duration: Duration,
        destination: Addresses,
        message: Box<Payloads>,
    },
    Cancel(Addresses),
}

pub struct WatchDogAgent {
    _address: Addresses,
    active_timers: HashMap<Addresses, JoinHandle<()>>,
}

impl Agent for WatchDogAgent {
    type Address = Addresses;
    type Message = postmaster::Message;
    type Config = ();

    async fn create(address: Self::Address, _config: Self::Config) -> Self {
        Self {
            _address: address,
            active_timers: HashMap::new(),
        }
    }

    async fn run(mut self, mut inbox: Inbox<Self::Message>) -> ! {
        loop {
            let received_message = inbox.recv().await.unwrap();
            match received_message.payload {
                Payloads::WatchDogMessage(timer_message) => {
                    self.handle_timer_message(timer_message).await;
                }
                _ => {
                    warn!("WatchDogAgent received unsupported message type");
                }
            }
        }
    }
}

impl WatchDogAgent {
    async fn handle_timer_message(&mut self, timer_message: TimerMessage) {
        match timer_message {
            TimerMessage::Start {
                duration,
                destination,
                message,
            } => {
                self.start_timer(duration, destination, message).await;
            }
            TimerMessage::Cancel(destination) => {
                self.cancel_timer(destination).await;
            }
        }
    }
    async fn start_timer(
        &mut self,
        duration: Duration,
        address: Addresses,
        message: Box<Payloads>,
    ) {
        // If an active timer already exists for this address, remove and cancel it
        if let Some(old_handle) = self.active_timers.remove(&address) {
            trace!("Resetting existing timer for address {:?}", address);
            old_handle.abort(); // Kills the old background sleep task cleanly
        }

        let target_address = address.clone();
        let handle = tokio::spawn(async move {
            tokio::time::sleep(duration).await;
            info!(
                "Timer expired for address {:?}, sending message: {:?}",
                target_address, message
            );
            match postmaster::send(target_address.clone(), Addresses::WatchDog, *message).await {
                Ok(_) => (),
                Err(e) => warn!("Failed to send message: {:?}", e),
            }
            match postmaster::send(
                Addresses::WatchDog,
                Addresses::WatchDog,
                Payloads::WatchDogMessage(TimerMessage::Cancel(target_address.clone())),
            )
            .await
            {
                Ok(_) => (),
                Err(e) => warn!("Failed to send TimerExpired message: {:?}", e),
            }
        });

        self.active_timers.insert(address, handle);
    }
    async fn cancel_timer(&mut self, address: Addresses) {
        trace!("Cancelling timer for address {:?}", address);

        if let Some(handle) = self.active_timers.remove(&address) {
            handle.abort();
        } else {
            // Demoted from warn! to trace! because self-cleanup or rapid resets
            // will naturally hit this branch when a timer is already gone.
            trace!(
                "Timer for address {:?} was already removed or reset",
                address
            );
        }
    }
}
