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
use tokio::sync::mpsc::Sender;
use tracing::{info, warn};

use crate::{
    agents::{
        Addresses, Payloads,
        inputs::Button,
        screen::ui_display::{ScreenData, ScreenMessage, UIDisplay},
    },
    database::Database,
};

pub const SCREEN_WIDTH: u8 = 16;
pub const SCREEN_HEIGHT: usize = 2;

/// Due to the FTDI library's synchronous nature and the LiquidCrystal library's design, this screen implementation is not async thread safe.
/// It should be used in a single-threaded context to avoid concurrency issues with the FTDI device and thus all pin mappings are fixed.
pub struct FtdiScreenAgent {
    _address: Addresses,
    database: Database,
    current_power: Power,
    average_power: Power,
    current_screen: ScreenData,
    screen_tx: Sender<ScreenData>,
}

pub struct Config {
    pub database: Database,
    pub screen_tx: Sender<ScreenData>,
}
impl Agent for FtdiScreenAgent {
    type Address = crate::Addresses;
    type Message = crate::postmaster::Message;
    type Config = Config;

    async fn create(address: Self::Address, config: Self::Config) -> Self {
        Self {
            _address: address,
            database: config.database,
            current_power: Power::default(),
            average_power: Power::default(),
            current_screen: ScreenData::Message(ScreenMessage::Custom {
                title: "Initializing...".to_string(),
                content: "".to_string(),
            }),
            screen_tx: config.screen_tx,
        }
    }

    async fn run(mut self, mut inbox: Inbox<Self::Message>) -> ! {
        loop {
            let received_message = inbox.recv().await.unwrap();
            match received_message.payload {
                Payloads::ButtonPressed(button) => {
                    let current_screen = self.get_current_screen();
                    let new_screen = match button {
                        Button::NextScreen => self.next(current_screen),
                        Button::PreviousScreen => self.previous(current_screen),
                    };
                    self.update_display(new_screen).await;
                }
                Payloads::ScreenUpdate(message) => {
                    self.update_display(ScreenData::Message(message)).await;
                }
                Payloads::PowerReading(reading) => {
                    self.current_power = reading.reading.active_power;
                    if let ScreenData::Instantaneous(_) = self.get_current_screen() {
                        self.update_display(ScreenData::Instantaneous(self.current_power))
                            .await;
                    };
                }
                Payloads::AveragePowerUpdate(reading) => {
                    self.average_power = reading;
                    if let ScreenData::Average(_) = self.get_current_screen() {
                        self.update_display(ScreenData::Average(self.average_power))
                            .await;
                    };
                }
                _ => {
                    warn!(payload = ?received_message.payload, "FtdiScreenAgent received an unknown message");
                }
            }
        }
    }
}

impl FtdiScreenAgent {
    pub fn next(&self, current_screen: ScreenData) -> ScreenData {
        match current_screen {
            ScreenData::Instantaneous(_) => ScreenData::Average(self.average_power),
            ScreenData::Average(_) => ScreenData::Daily(self.database.get_daily_energy()),
            ScreenData::Daily(_) => {
                ScreenData::Monthly(self.database.get_monthly_energy().total_energy)
            }
            ScreenData::Monthly(_) => {
                ScreenData::Yearly(self.database.get_yearly_energy().total_energy)
            }
            ScreenData::Yearly(_) => ScreenData::Instantaneous(self.current_power),
            _ => ScreenData::Instantaneous(self.current_power),
        }
    }
    pub fn previous(&self, current_screen: ScreenData) -> ScreenData {
        match current_screen {
            ScreenData::Average(_) => ScreenData::Instantaneous(self.current_power),
            ScreenData::Instantaneous(_) => {
                ScreenData::Yearly(self.database.get_yearly_energy().total_energy)
            }
            ScreenData::Daily(_) => ScreenData::Average(self.average_power),
            ScreenData::Monthly(_) => ScreenData::Daily(self.database.get_daily_energy()),
            ScreenData::Yearly(_) => {
                ScreenData::Monthly(self.database.get_monthly_energy().total_energy)
            }
            _ => ScreenData::Instantaneous(self.current_power),
        }
    }
}

impl UIDisplay for FtdiScreenAgent {
    async fn update_display(&mut self, screen_data: ScreenData) {
        match self.screen_tx.send(screen_data.clone()).await {
            Ok(()) => {
                info!("Sent screen update successfully");
            }
            Err(err) => warn!("Failed to send screen update: {:?}", err),
        }
        self.current_screen = screen_data;
    }

    fn get_current_screen(&self) -> ScreenData {
        self.current_screen.clone()
    }
}
