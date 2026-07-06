use crate::{
    agents::{Addresses, Payloads, inputs::buttons::Button},
    postmaster,
};
use rpi_pal::gpio::{Error, Gpio, InputPin, Trigger};
use std::time::Duration;
use tracing::{error, info, trace};

pub struct GPIOButton {
    button_pin: InputPin,
}

pub struct Config {
    pub subscribers: Vec<Addresses>,
    pub button_pin: u8,
    pub button: Button,
    pub debounce: Duration,
}

impl GPIOButton {
    pub fn new(config: Config) -> Result<Self, Error> {
        let input_pin = Gpio::new()?.get(config.button_pin)?.into_input_pullup();

        let mut button = Self {
            button_pin: input_pin,
        };
        button
            .button_pin
            .set_async_interrupt(Trigger::RisingEdge, Some(config.debounce), move |_| {
                button_pressed(config.subscribers.clone(), config.button);
            })
            .expect("Failed to set up GPIO button interrupt");

        Ok(button)
    }
}

fn button_pressed(subscribers: Vec<Addresses>, button: Button) {
    trace!(button = ?button, "GPIO button pressed");
    for subscriber in &subscribers {
        match postmaster::try_send(
            *subscriber,
            Addresses::Button,
            Payloads::ButtonPressed(button),
        ) {
            Ok(_) => {}
            Err(e) => {
                error!(error = ?e, "Failed to send button pressed message to subscriber: {:?}", subscriber);
            }
        }
    }
}

pub struct GpioButtonHandler {
    _buttons: Vec<GPIOButton>,
}

impl GpioButtonHandler {
    pub fn new(configs: Vec<Config>) -> Self {
        let mut buttons = Vec::new();
        for config in configs {
            match GPIOButton::new(config) {
                Ok(button) => buttons.push(button),
                Err(e) => {
                    error!(error = ?e, "Failed to initialize GPIO button");
                }
            }
        }
        Self { _buttons: buttons }
    }
}
