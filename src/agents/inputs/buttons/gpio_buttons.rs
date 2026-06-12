use crate::agents::inputs::Button;
use rpi_pal::gpio::{InputPin, Trigger};

pub struct GPIOButton {
    address: Addresses,
    button_pin: InputPin,
    button: Button,
    subscribers: Vec<Addresses>,
}

pub struct Config {
    pub subscribers: Vec<Addresses>,
    pub button_pin: InputPin,
    pub button: Button,
    pub debounce: Duration,
}

impl GPIOButton {
    pub fn new(config: Config) -> Self {
        let agent = Self {
            address: Addresses::Button,
            button: config.button,
            button_pin: config.button_pin,
            subscribers: config.subscribers,
        };

        agent
            .button_pin
            .set_async_interrupt(Trigger::RisingEdge, config.debounce, || {
                agent.button_pressed();
            });

        agent
    }

    fn button_pressed(&self) {
        for subscriber in &self.subscribers {
            match postmaster::send(
                *subscriber,
                Addresses::Button,
                Payloads::ButtonPressed(self.button),
            ) {
                Ok(_) => {}
                Err(e) => {
                    error!(error = ?e, "Failed to send button pressed message to subscriber");
                }
            }
        }
    }
}
