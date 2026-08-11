use post_haste::agent::{Agent, Inbox};
use tracing::info;

use crate::{Addresses, postmaster};

pub struct DebugAgent {
    _address: Addresses,
}

impl Agent for DebugAgent {
    type Address = Addresses;
    type Message = postmaster::Message;
    type Config = ();

    async fn create(address: Self::Address, _config: Self::Config) -> Self {
        Self { _address: address }
    }

    async fn run(self, mut inbox: Inbox<Self::Message>) -> ! {
        loop {
            let received_message = inbox
                .recv()
                .await
                .expect("DebugAgent inbox closed; agent can no longer receive updates");
            info!(payload = ?received_message.payload, "DebugAgent received message");
        }
    }
}
