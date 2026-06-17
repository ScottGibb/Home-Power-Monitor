use std::time::Duration;

use post_haste::agent::{Agent, Inbox};
use serde::Deserialize;
use serde_with::DurationSeconds;
use serde_with::serde_as;
use tracing::{info, warn};

use crate::{
    Addresses,
    agents::{
        Payloads::{self, ButtonPressed},
        inputs::buttons::Button,
        watch_dog_agent::TimerMessage,
    },
    postmaster,
};

pub struct BackLightTimerAgent {
    address: Addresses,
    screen_addresses: Vec<Addresses>,
    screen_timeout: Duration,
}

#[serde_as]
#[derive(Deserialize, Debug, Clone)]
pub struct Config {
    #[serde(skip)]
    pub screen_addresses: Vec<Addresses>,
    #[serde_as(as = "DurationSeconds<String>")]
    #[serde(rename = "screen_timeout_seconds")]
    pub screen_timeout: Duration,
}
impl Agent for BackLightTimerAgent {
    type Address = Addresses;
    type Message = postmaster::Message;
    type Config = Config;

    async fn create(address: Self::Address, config: Self::Config) -> Self {
        Self {
            address,
            screen_addresses: config.screen_addresses,
            screen_timeout: config.screen_timeout,
        }
    }

    async fn run(self, mut inbox: Inbox<Self::Message>) -> ! {
        loop {
            let received_message = inbox.recv().await.unwrap();
            match received_message.payload {
                Payloads::ButtonPressed(button) => match button {
                    Button::TurnOnBacklight => {
                        self.handle_turn_on_backlight(button).await;
                    }
                    _ => {}
                },
                _ => {
                    warn!(
                        "PresenceDetectorAgent received unexpected payload: {:?}",
                        received_message.payload
                    );
                }
            }
        }
    }
}

impl BackLightTimerAgent {
    async fn handle_turn_on_backlight(&self, button_press: Button) {
        // Send out Turn on Backlight message to all screen addresses
        for screen_address in &self.screen_addresses {
            match postmaster::send(*screen_address, self.address, ButtonPressed(button_press)).await
            {
                Ok(_) => {}
                Err(_) => warn!(
                    "BackLightTimerAgent failed to send ButtonPressed message to screen address: {:?}",
                    screen_address
                ),
            }
        }
        // Send out WatchDogMessage to all screen addresses to start the timer
        for address in &self.screen_addresses {
            match postmaster::send(
                *address,
                self.address,
                Payloads::WatchDogMessage(TimerMessage::Start {
                    duration: self.screen_timeout,
                    destination: *address,
                    message: Box::new(Payloads::ButtonPressed(Button::TurnOffBacklight)),
                }),
            )
            .await
            {
                Ok(_) => {}
                Err(_) => warn!(
                    "BackLightTimerAgent failed to send WatchDogMessage to screen address: {:?}",
                    address
                ),
            }
        }
    }
}
