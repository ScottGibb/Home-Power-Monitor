use post_haste::agent::{Agent, Inbox};
use serde_with::{DurationSeconds, serde_as};
use std::time::Duration;
use tokio::task::JoinHandle;
use tracing::{info, trace, warn};

use crate::agents::{Addresses, Payloads, inputs::buttons::Button, postmaster};

#[derive(Debug, Clone, PartialEq)]
pub enum TimerMessage {
    Cancel,
}

pub struct ScreenWatchDogAgent {
    address: Addresses,
    active_timer: Option<JoinHandle<()>>,
    timeout: Duration,
    screens: Vec<Addresses>,
}

#[serde_as]
#[derive(serde::Deserialize)]
pub struct Config {
    #[serde_as(as = "DurationSeconds<String>")]
    #[serde(rename = "screen_timeout_seconds")]
    pub screen_timeout: Duration,
    #[serde(skip)]
    pub screens: Vec<Addresses>,
}

impl Agent for ScreenWatchDogAgent {
    type Address = Addresses;
    type Message = postmaster::Message;
    type Config = Config;

    async fn create(address: Self::Address, config: Self::Config) -> Self {
        Self {
            address,
            active_timer: None,
            timeout: config.screen_timeout,
            screens: config.screens,
        }
    }

    async fn run(mut self, mut inbox: Inbox<Self::Message>) -> ! {
        loop {
            let received_message = inbox.recv().await.unwrap();
            match received_message.payload {
                Payloads::WatchDogMessage(_timer_message) => {
                    self.cancel_timer().await;
                }
                Payloads::ButtonPressed(_button) => {
                    self.start_timer().await;
                }
                _ => {
                    warn!(
                        "Received unexpected message payload: {:?}",
                        received_message.payload
                    );
                }
            }
        }
    }
}

impl ScreenWatchDogAgent {
    async fn handle_turn_on_event(&mut self, button: Button) {
        // Send out a message to turn the screens on if they are off and the user has interacted with the system

        match button {
            Button::NextScreen | Button::PreviousScreen => {
                for screen in &self.screens {
                    let target_address = *screen;
                    match postmaster::send(
                        target_address,
                        self.address,
                        Payloads::ButtonPressed(Button::TurnOnBacklight),
                    )
                    .await
                    {
                        Ok(_) => (),
                        Err(e) => warn!(
                            "Failed to send watchdog broadcast to {:?}: {:?}",
                            target_address, e
                        ),
                    }
                }
            }
            _ => {
                // Ignore other button presses for turning on the backlight as they handle the screen themselves
            }
        }
    }

    async fn start_timer(&mut self) {
        // 1. Clear out and kill any existing timer task first
        if let Some(old_handle) = self.active_timer.take() {
            old_handle.abort();
        }

        trace!("Starting new timer for {:?}", self.timeout);
        // 2. Clone fields outside the async block to satisfy the 'static lifetime constraint
        let timeout = self.timeout; // Duration implements Copy, no .clone() needed
        let screens = self.screens.clone();
        let address = self.address.clone();
        // 3. Spawn the background task with full ownership of the cloned items
        let handle = tokio::spawn(async move {
            tokio::time::sleep(timeout).await;
            trace!("Watchdog timer elapsed, broadcasting TurnOffBacklight to screens");
            // Timer has elapsed without being aborted, broadcast power-off
            for screen in &screens {
                let target_address = *screen;

                match postmaster::send(
                    target_address,
                    address,
                    Payloads::ButtonPressed(Button::TurnOffBacklight),
                )
                .await
                {
                    Ok(_) => (),
                    Err(e) => warn!(
                        "Failed to send watchdog broadcast to {:?}: {:?}",
                        target_address, e
                    ),
                }
            }
        });

        // 4. Save the handle back to self so it can be aborted later
        self.active_timer = Some(handle);
    }

    async fn cancel_timer(&mut self) {
        trace!("Cancelling timer");

        if let Some(handle) = self.active_timer.take() {
            handle.abort();
        } else {
            trace!("Timer was already removed or reset");
        }
    }
}
