use std::time::Duration;

use jsy_mk_194_rs::units::{Energy, Power, kilowatt_hour};
use post_haste::agent::{Agent, Inbox};
use rust_decimal::Decimal;
use tracing::{info, trace, warn};

use crate::{
    Addresses,
    agents::{
        Payloads,
        calculators::{accumalator_agent::AccumulatedEnergyUpdate, cost_agent::CostMessage},
        inputs::{
            buttons::Button,
            database_reader_agent::{DatabaseReaderMessage, Topic},
            power_meter_agent::PowerReading,
        },
        screen::{
            self,
            screens::liquid_crystal_screen,
            ui_display::{BacklightState, ScreenData, ScreenParamaters, UIDisplay},
        },
    },
    postmaster,
};

pub struct ScreenAgent<S: UIDisplay<WIDTH, HEIGHT>, const WIDTH: usize, const HEIGHT: usize> {
    _address: Addresses,
    screen: S,
    screen_paramaters: ScreenParamaters,
    listeners: Vec<Addresses>,
}

pub struct Config<S: UIDisplay<WIDTH, HEIGHT>, const WIDTH: usize, const HEIGHT: usize> {
    pub screen: S,
    pub listeners: Vec<Addresses>,
}

pub const SCREEN_WIDTH: usize = liquid_crystal_screen::SCREEN_WIDTH as usize;
pub const SCREEN_HEIGHT: usize = liquid_crystal_screen::SCREEN_HEIGHT;

pub type StandardScreenAgent<S> = ScreenAgent<S, SCREEN_WIDTH, SCREEN_HEIGHT>;
pub type StandardScreenConfig<S> = Config<S, SCREEN_WIDTH, SCREEN_HEIGHT>;

impl<S> Agent for ScreenAgent<S, SCREEN_WIDTH, SCREEN_HEIGHT>
where
    S: UIDisplay<SCREEN_WIDTH, SCREEN_HEIGHT>,
{
    type Address = Addresses;
    type Message = postmaster::Message;
    type Config = StandardScreenConfig<S>;

    async fn create(address: Self::Address, config: Self::Config) -> Self {
        let screen_paramaters = ScreenParamaters {
            screen_agent_address: address,
            ..Default::default()
        };
        Self {
            _address: address,
            screen: config.screen,
            screen_paramaters,
            listeners: config.listeners,
        }
    }

    async fn run(mut self, mut inbox: Inbox<Self::Message>) -> ! {
        loop {
            let received_message = inbox
                .recv()
                .await
                .expect("ScreenAgent inbox closed; agent can no longer receive updates");
            match received_message.payload {
                Payloads::ScreenUpdate(message) => {
                    self.update_display(ScreenData::Message(message)).await;
                }
                Payloads::ButtonPressed(button) => {
                    self.handle_button_press(button).await;
                }
                Payloads::PowerReading(reading) => {
                    self.handle_power_update(reading).await;
                }
                Payloads::AveragePowerUpdate(reading) => {
                    self.handle_average_power_update(reading).await;
                }
                Payloads::AccumalatedEnergyUpdate(reading) => {
                    self.handle_accumalated_energy_update(reading).await;
                }
                Payloads::DatabaseReader(message) => {
                    self.handle_database_update(message).await;
                }
                Payloads::CostUpdate(message) => {
                    self.handle_cost_update(message).await;
                }
                payload => {
                    warn!(?payload, "ScreenAgent received an unknown message");
                }
            }
        }
    }
}

impl<S> ScreenAgent<S, SCREEN_WIDTH, SCREEN_HEIGHT>
where
    S: UIDisplay<SCREEN_WIDTH, SCREEN_HEIGHT>,
{
    async fn update_display(&mut self, screen_data: ScreenData<SCREEN_WIDTH, SCREEN_HEIGHT>) {
        let update = (!self.listeners.is_empty()).then(|| screen_data.to_screen_message());

        self.screen.update_display(screen_data).await;

        if let Some(update) = update {
            for listener in &self.listeners {
                let payload = Payloads::ScreenUpdate(update.clone());
                if let Err(error) = postmaster::send(*listener, self._address, payload).await {
                    warn!(?listener, ?error, "Failed to notify screen listener");
                }
            }
        }
    }

    async fn handle_cost_update(&mut self, message: CostMessage) {
        match message {
            CostMessage::DailyCostUpdate(cost) => {
                self.screen_paramaters.daily_cost = cost;
                if let ScreenData::DailyCost(_) = self.screen.get_current_screen() {
                    self.update_display(ScreenData::DailyCost(self.screen_paramaters.daily_cost))
                        .await;
                };
            }
            CostMessage::MonthlyCostUpdate(cost) => {
                self.screen_paramaters.monthly_cost = cost;
                if let ScreenData::MonthlyCost(_) = self.screen.get_current_screen() {
                    self.update_display(ScreenData::MonthlyCost(
                        self.screen_paramaters.monthly_cost,
                    ))
                    .await;
                };
            }
            CostMessage::YearlyCostUpdate(cost) => {
                self.screen_paramaters.yearly_cost = cost;
                if let ScreenData::YearlyCost(_) = self.screen.get_current_screen() {
                    self.update_display(ScreenData::YearlyCost(self.screen_paramaters.yearly_cost))
                        .await;
                };
            }
            CostMessage::AccumulatedCostUpdate(cost) => {
                self.screen_paramaters.daily_cost = cost;
                if let ScreenData::DailyCost(_) = self.screen.get_current_screen() {
                    self.update_display(ScreenData::DailyCost(self.screen_paramaters.daily_cost))
                        .await;
                };
            }
        }
    }
    async fn handle_database_update(&mut self, message: DatabaseReaderMessage) {
        match message {
            DatabaseReaderMessage::Reading(reading, value) => match reading {
                Topic::Monthly => {
                    self.screen_paramaters.monthly_energy = value;
                    if let ScreenData::Monthly(_) = self.screen.get_current_screen() {
                        self.update_display(ScreenData::Monthly(
                            self.screen_paramaters.monthly_energy,
                        ))
                        .await;
                    };
                }
                Topic::Yearly => {
                    self.screen_paramaters.yearly_energy = value;
                    if let ScreenData::Yearly(_) = self.screen.get_current_screen() {
                        self.update_display(ScreenData::Yearly(
                            self.screen_paramaters.yearly_energy,
                        ))
                        .await;
                    };
                }
                _ => {
                    warn!("ScreenAgent received an unknown reading type in database message");
                }
            },

            _ => {
                warn!("ScreenAgent received an unknown message type");
            }
        }
    }

    async fn handle_accumalated_energy_update(&mut self, reading: AccumulatedEnergyUpdate) {
        self.screen_paramaters.daily_energy = reading.energy;
        if let ScreenData::DailyEnergy(_) = self.screen.get_current_screen() {
            self.update_display(ScreenData::DailyEnergy(self.screen_paramaters.daily_energy))
                .await;
        };
    }

    async fn handle_average_power_update(&mut self, reading: Power) {
        self.screen_paramaters.average_power = reading;
        if let ScreenData::Average(_) = self.screen.get_current_screen() {
            self.update_display(ScreenData::Average(self.screen_paramaters.average_power))
                .await;
        };
    }

    async fn handle_power_update(&mut self, reading: PowerReading) {
        // Update Internal Power State
        self.screen_paramaters.current_power = reading.reading.active_power;
        if let ScreenData::Instantaneous(_) = self.screen.get_current_screen() {
            self.update_display(ScreenData::Instantaneous(
                self.screen_paramaters.current_power,
            ))
            .await;
        };
    }
    async fn handle_button_press(&mut self, button: Button) {
        let current_screen = self.screen.get_current_screen();
        let new_screen = match button {
            Button::NextScreen => self.screen_paramaters.next(current_screen).await,
            Button::PreviousScreen => self.screen_paramaters.previous(current_screen).await,
            Button::ToggleBacklight => {
                match self.screen.toggle_backlight() {
                    Ok(_) => {}
                    Err(err) => {
                        warn!(error = ?err, "ScreenAgent failed to toggle backlight state");
                    }
                }
                current_screen
            }
            Button::TurnOnBacklight => {
                match self.screen.set_backlight_state(BacklightState::On) {
                    Ok(_) => {}
                    Err(err) => {
                        warn!(error = ?err, "ScreenAgent failed to turn on backlight");
                    }
                }
                current_screen
            }
            Button::TurnOffBacklight => {
                match self.screen.set_backlight_state(BacklightState::Off) {
                    Ok(_) => {}
                    Err(err) => {
                        warn!(error = ?err, "ScreenAgent failed to turn off backlight");
                    }
                }
                current_screen
            }
        };
        self.update_display(new_screen).await;
    }
}
