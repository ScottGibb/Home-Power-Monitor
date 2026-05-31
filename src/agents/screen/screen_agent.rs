use jsy_mk_194_rs::units::{Energy, Power};
use post_haste::agent::{Agent, Inbox};
use tracing::{info, warn};

use crate::{
    Addresses,
    agents::{
        Payloads,
        inputs::Button,
        screen::{
            self,
            ui_display::{ScreenData, UIDisplay},
        },
    },
    database::Database,
    postmaster,
};

pub struct ScreenAgent<S: UIDisplay> {
    _address: Addresses,
    screen: S,
    database: Database,
    current_power: Power,
    average_power: Power,
}

pub struct Config<S: UIDisplay> {
    pub screen: S,
    pub database: Database,
}
impl<S: UIDisplay> Agent for ScreenAgent<S> {
    type Address = Addresses;
    type Message = postmaster::Message;
    type Config = Config<S>;

    async fn create(_address: Self::Address, config: Self::Config) -> Self {
        Self {
            _address,
            screen: config.screen,
            current_power: Power::default(),
            average_power: Power::default(),
            database: config.database,
        }
    }

    async fn run(mut self, mut inbox: Inbox<Self::Message>) -> ! {
        loop {
            let received_message = inbox.recv().await.unwrap();
            match received_message.payload {
                Payloads::ButtonPressed(button) => {
                    let current_screen = self.screen.get_current_screen();
                    let new_screen = match button {
                        Button::NextScreen => self.next(current_screen),
                        Button::PreviousScreen => self.previous(current_screen),
                    };
                    self.screen.update_display(new_screen).await;
                }
                Payloads::ScreenUpdate(message) => {
                    self.screen
                        .update_display(ScreenData::Message(message))
                        .await;
                }
                Payloads::PowerReading(reading) => {
                    // Update Internal Power State
                    self.current_power = reading.reading.active_power;
                    if let ScreenData::Instantaneous(_) = self.screen.get_current_screen() {
                        self.screen
                            .update_display(ScreenData::Instantaneous(self.current_power))
                            .await;
                    };
                }
                Payloads::AveragePowerUpdate(reading) => {
                    self.average_power = reading;
                    if let ScreenData::Average(_) = self.screen.get_current_screen() {
                        self.screen
                            .update_display(ScreenData::Average(self.average_power))
                            .await;
                    };
                }
                _ => {
                    warn!("ScreenAgent received an unknown message");
                }
            }
        }
    }
}

impl<S: UIDisplay> ScreenAgent<S> {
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
