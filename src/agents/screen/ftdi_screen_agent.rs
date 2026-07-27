use embedded_hal::digital::OutputPin;
use embedded_hal_async::delay::DelayNs;
use ftdi::Device;
use ftdi_embedded_hal::libftd2xx::Ftdi;
use jsy_mk_194_rs::units::{Energy, Power};
use liquid_crystal::{
    Async, BusBits, Commands, LCD16X2, Layout, LiquidCrystal, Parallel,
    SendType::{self, Text},
};
use post_haste::agent::{Agent, Inbox};
use rust_decimal::Decimal;
use tokio::sync::mpsc::Sender;
use tracing::{info, trace, warn};

use crate::{
    agents::{
        Addresses, Payloads,
        calculators::cost_agent::CostMessage,
        inputs::{
            buttons::Button,
            database_reader_agent::{DatabaseReaderMessage, Topic},
        },
        screen::{
            screen_message::ScreenMessage,
            ui_display::{BacklightState, Error, ScreenData, ScreenParamaters, UIDisplay},
        },
    },
    database::database_reader::DatabaseReader,
};

pub const SCREEN_WIDTH: usize = 16;
pub const SCREEN_HEIGHT: usize = 2;

/// Due to the FTDI library's synchronous nature and the LiquidCrystal library's design, this screen implementation is not async thread safe.
/// It should be used in a single-threaded context to avoid concurrency issues with the FTDI device and thus all pin mappings are fixed.
pub struct FtdiScreenAgent {
    _address: Addresses,
    paramaters: ScreenParamaters,
    current_screen: ScreenData,
    screen_tx: Sender<FtdiMessage>,
    backlight_state: BacklightState,
    listeners: Vec<Addresses>,
}

#[derive(Debug, Clone)]
pub enum FtdiMessage {
    UpdateDisplay(ScreenData),
    SetBacklightState(BacklightState),
}

pub struct Config {
    pub screen_tx: Sender<FtdiMessage>,
    pub listeners: Vec<Addresses>,
}
impl Agent for FtdiScreenAgent {
    type Address = crate::Addresses;
    type Message = crate::postmaster::Message;
    type Config = Config;

    async fn create(address: Self::Address, config: Self::Config) -> Self {
        let screen_paramaters = ScreenParamaters {
            screen_agent_address: address,
            ..Default::default()
        };
        Self {
            _address: address,
            paramaters: screen_paramaters,
            current_screen: ScreenData::Message(
                ScreenMessage::builder()
                    .title("Initializing...")
                    .content([""])
                    .build()
                    .expect("initialization message must fit the display"),
            ),
            screen_tx: config.screen_tx,
            backlight_state: BacklightState::Off,
            listeners: config.listeners,
        }
    }

    async fn run(mut self, mut inbox: Inbox<Self::Message>) -> ! {
        loop {
            let received_message = inbox
                .recv()
                .await
                .expect("FtdiScreenAgent inbox closed; agent can no longer receive updates");
            match received_message.payload {
                Payloads::ButtonPressed(button) => {
                    let current_screen = self.get_current_screen();
                    let new_screen = match button {
                        Button::NextScreen => self.paramaters.next(current_screen).await,
                        Button::PreviousScreen => self.paramaters.previous(current_screen).await,
                        Button::ToggleBacklight => {
                            match self.toggle_backlight() {
                                Ok(_) => {}
                                Err(_) => warn!("Failed to toggle backlight state"),
                            }
                            current_screen
                        }
                        Button::TurnOnBacklight => {
                            match self.set_backlight_state(BacklightState::On) {
                                Ok(_) => {}
                                Err(_) => warn!("Failed to turn on backlight"),
                            }
                            current_screen
                        }
                        Button::TurnOffBacklight => {
                            match self.set_backlight_state(BacklightState::Off) {
                                Ok(_) => {}
                                Err(_) => warn!("Failed to turn off backlight"),
                            }
                            current_screen
                        }
                    };
                    self.update_display(new_screen).await;
                }
                Payloads::ScreenUpdate(message) => {
                    self.update_display(ScreenData::Message(message)).await;
                }
                Payloads::PowerReading(reading) => {
                    self.paramaters.current_power = reading.reading.active_power;
                    if let ScreenData::Instantaneous(_) = self.get_current_screen() {
                        self.update_display(ScreenData::Instantaneous(
                            self.paramaters.current_power,
                        ))
                        .await;
                    };
                }
                Payloads::AveragePowerUpdate(reading) => {
                    self.paramaters.average_power = reading;
                    if let ScreenData::Average(_) = self.get_current_screen() {
                        self.update_display(ScreenData::Average(self.paramaters.average_power))
                            .await;
                    };
                }
                Payloads::AccumalatedEnergyUpdate(reading) => {
                    self.paramaters.daily_energy = reading.energy;
                    match self.get_current_screen() {
                        ScreenData::DailyEnergy(_) => {
                            self.update_display(ScreenData::DailyEnergy(
                                self.paramaters.daily_energy,
                            ))
                            .await;
                        }
                        ScreenData::DailyCost(_) => {
                            self.update_display(ScreenData::DailyCost(self.paramaters.daily_cost))
                                .await;
                        }
                        _ => {}
                    }
                }
                Payloads::DatabaseReader(message) => match message {
                    DatabaseReaderMessage::Reading(reading, value) => match reading {
                        Topic::Monthly => {
                            self.paramaters.monthly_energy = value;
                            if let ScreenData::Monthly(_) = self.get_current_screen() {
                                self.update_display(ScreenData::Monthly(
                                    self.paramaters.monthly_energy,
                                ))
                                .await;
                            };
                        }
                        Topic::Yearly => {
                            self.paramaters.yearly_energy = value;
                            if let ScreenData::Yearly(_) = self.get_current_screen() {
                                self.update_display(ScreenData::Yearly(
                                    self.paramaters.yearly_energy,
                                ))
                                .await;
                            };
                        }
                        _ => {
                            warn!(
                                "ScreenAgent received an unknown reading type in database message"
                            );
                        }
                    },

                    _ => {
                        warn!("ScreenAgent received an unknown message type");
                    }
                },
                Payloads::CostUpdate(message) => match message {
                    CostMessage::AccumulatedCostUpdate(cost) => {
                        self.paramaters.daily_cost = cost;
                        if let ScreenData::DailyCost(_) = self.get_current_screen() {
                            self.update_display(ScreenData::DailyCost(self.paramaters.daily_cost))
                                .await;
                        };
                    }
                    CostMessage::MonthlyCostUpdate(decimal) => {
                        self.paramaters.monthly_cost = decimal;
                        if let ScreenData::MonthlyCost(_) = self.get_current_screen() {
                            self.update_display(ScreenData::MonthlyCost(
                                self.paramaters.monthly_cost,
                            ))
                            .await;
                        };
                    }
                    CostMessage::YearlyCostUpdate(decimal) => {
                        self.paramaters.yearly_cost = decimal;
                        if let ScreenData::YearlyCost(_) = self.get_current_screen() {
                            self.update_display(ScreenData::YearlyCost(
                                self.paramaters.yearly_cost,
                            ))
                            .await;
                        };
                    }
                    _ => {}
                },
                _ => {
                    warn!(payload = ?received_message.payload, "ScreenAgent received an unknown message");
                }
            }
        }
    }
}

impl UIDisplay<SCREEN_WIDTH, SCREEN_HEIGHT> for FtdiScreenAgent {
    async fn update_display(&mut self, screen_data: ScreenData) {
        let update = (!self.listeners.is_empty()).then(|| screen_data.to_screen_message());

        let message = FtdiMessage::UpdateDisplay(screen_data.clone());
        match self.screen_tx.send(message).await {
            Ok(()) => {
                trace!("Sent screen update successfully");
            }
            Err(err) => warn!("Failed to send screen update: {:?}", err),
        }
        self.current_screen = screen_data;

        if let Some(update) = update {
            for listener in &self.listeners {
                if let Err(error) = crate::postmaster::send(
                    *listener,
                    self._address,
                    Payloads::ScreenUpdate(update.clone()),
                )
                .await
                {
                    warn!(?listener, ?error, "Failed to notify screen listener");
                }
            }
        }
    }

    fn get_current_screen(&self) -> ScreenData {
        self.current_screen.clone()
    }

    fn toggle_backlight(&mut self) -> Result<(), Error> {
        match self.get_backlight_state() {
            Ok(BacklightState::On) => self.set_backlight_state(BacklightState::Off),
            Ok(BacklightState::Off) => self.set_backlight_state(BacklightState::On),
            Err(e) => {
                warn!("Failed to get backlight state: {:?}", e);
                Err(Error::BacklightError)
            }
        }
    }

    fn get_backlight_state(&self) -> Result<BacklightState, Error> {
        Ok(self.backlight_state.clone())
    }

    fn set_backlight_state(&mut self, state: BacklightState) -> Result<(), Error> {
        let message = FtdiMessage::SetBacklightState(state.clone());
        match self.screen_tx.try_send(message) {
            Ok(()) => {
                trace!("Sent backlight state update successfully");
                self.backlight_state = state;
                Ok(())
            }
            Err(err) => {
                warn!("Failed to send backlight state update: {:?}", err);
                Err(Error::BacklightError)
            }
        }
    }
}
