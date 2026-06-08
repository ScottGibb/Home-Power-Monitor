use jsy_mk_194_rs::units::{Energy, Power};
use post_haste::agent::{Agent, Inbox};
use rust_decimal::Decimal;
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
    database::database_reader::DatabaseReader,
    postmaster,
};

pub struct ScreenAgent<S: UIDisplay> {
    _address: Addresses,
    screen: S,
    current_power: Power,
    average_power: Power,
    daily_cost: Decimal,
    daily_energy: Energy,

    monthly_cost: Decimal,
    monthly_energy: Energy,

    yearly_cost: Decimal,
    yearly_energy: Energy,
}

pub struct Config<S: UIDisplay> {
    pub screen: S,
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
            daily_cost: Decimal::default(),
            daily_energy: Energy::default(),
            monthly_cost: Decimal::default(),
            monthly_energy: Energy::default(),
            yearly_cost: Decimal::default(),
            yearly_energy: Energy::default(),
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
                Payloads::AccumalatedEnergyUpdate(reading) => {
                    self.daily_cost = reading.cost;
                    self.daily_energy = reading.energy;
                    info!(daily_energy = ?self.daily_energy, daily_cost = ?self.daily_cost, "Received new accumulated energy update");
                    match self.screen.get_current_screen() {
                        ScreenData::DailyEnergy(_) => {
                            self.screen
                                .update_display(ScreenData::DailyEnergy(self.daily_energy))
                                .await;
                        }
                        ScreenData::DailyCost(_) => {
                            self.screen
                                .update_display(ScreenData::DailyCost(self.daily_cost))
                                .await;
                        }
                        _ => {}
                    }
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
            ScreenData::Average(_) => ScreenData::DailyEnergy(self.daily_energy),
            ScreenData::DailyEnergy(_) => ScreenData::DailyCost(self.daily_cost),
            ScreenData::DailyCost(_) => ScreenData::Monthly(self.monthly_energy),
            ScreenData::Monthly(_) => ScreenData::Yearly(self.yearly_energy),
            ScreenData::Yearly(_) => ScreenData::Instantaneous(self.current_power),
            _ => ScreenData::Instantaneous(self.current_power),
        }
    }
    pub fn previous(&self, current_screen: ScreenData) -> ScreenData {
        match current_screen {
            ScreenData::Average(_) => ScreenData::Instantaneous(self.current_power),
            ScreenData::Instantaneous(_) => ScreenData::Yearly(self.yearly_energy),
            ScreenData::DailyEnergy(_) => ScreenData::Average(self.average_power),
            ScreenData::DailyCost(_) => ScreenData::DailyEnergy(self.daily_energy),
            ScreenData::Monthly(_) => ScreenData::DailyCost(self.daily_cost),
            ScreenData::Yearly(_) => ScreenData::Monthly(self.monthly_energy),
            _ => ScreenData::Instantaneous(self.current_power),
        }
    }
}
