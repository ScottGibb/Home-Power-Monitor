#[cfg(feature = "database")]
use std::time::Duration;

use embedded_hal::digital::PinState;
use jsy_mk_194_rs::units::{Energy, Power, kilowatt_hour, watt};
use rust_decimal::{Decimal, prelude::FromPrimitive};

use super::screen_message::ScreenMessage;

use crate::agents::{Addresses, screen::screen_agent::ScreenAgent};
#[cfg(feature = "database")]
use crate::{
    agents::{
        Payloads,
        inputs::database_reader_agent::{DatabaseReaderMessage, Topic},
    },
    postmaster,
};

pub trait UIDisplay<const WIDTH: usize, const HEIGHT: usize> {
    fn update_display(
        &mut self,
        screen_data: ScreenData<WIDTH, HEIGHT>,
    ) -> impl std::future::Future<Output = ()>;
    fn get_current_screen(&self) -> ScreenData<WIDTH, HEIGHT>;
    fn toggle_backlight(&mut self) -> Result<(), Error>;
    fn get_backlight_state(&self) -> Result<BacklightState, Error>;
    fn set_backlight_state(&mut self, state: BacklightState) -> Result<(), Error>;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    DisplayError,
    BacklightError,
}

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq)]
pub enum ScreenData<const WIDTH: usize = 16, const HEIGHT: usize = 2> {
    // The current running average of power being used
    Average(Power),
    // The current instantaneous power being used
    Instantaneous(Power),
    // The total energy used for the current day and the current power
    DailyEnergy(Energy),
    // The total cost for the day
    DailyCost(Decimal),
    // The total energy used for the month
    Monthly(Energy),
    // The total cost for the month
    MonthlyCost(Decimal),
    // The total energy used for the year
    Yearly(Energy),
    // The total cost for the year
    YearlyCost(Decimal),
    Message(ScreenMessage<WIDTH, HEIGHT>),
}

impl<const WIDTH: usize, const HEIGHT: usize> ScreenData<WIDTH, HEIGHT> {
    #[must_use]
    pub fn to_screen_message(&self) -> ScreenMessage<WIDTH, HEIGHT> {
        let mut buffer = [[' '; WIDTH]; HEIGHT];
        self.update_screen_buffer(&mut buffer);
        ScreenMessage::from_buffer(buffer)
    }

    /// Renders this screen state into a display-sized character buffer.
    pub fn update_screen_buffer(&self, buffer: &mut [[char; WIDTH]; HEIGHT]) {
        let (title, content) = match self {
            Self::Average(power) => ("Avg Power (W)", format!("{:.2}", power.get::<watt>())),
            Self::Instantaneous(power) => ("Inst Power (W)", format!("{:.2}", power.get::<watt>())),
            Self::DailyEnergy(energy) => (
                "Daily (kWh)",
                format!("{:.3}", energy.get::<kilowatt_hour>()),
            ),
            Self::DailyCost(cost) => ("Daily (£)", format!("{cost:.2}")),
            Self::Monthly(energy) => (
                "Monthly (kWh)",
                format!("{:.3}", energy.get::<kilowatt_hour>()),
            ),
            Self::MonthlyCost(cost) => ("Monthly (£)", format!("{cost:.2}")),
            Self::Yearly(energy) => (
                "Yearly (kWh)",
                format!("{:.3}", energy.get::<kilowatt_hour>()),
            ),
            Self::YearlyCost(cost) => ("Yearly (£)", format!("{cost:.2}")),
            Self::Message(message) => {
                *buffer = *message.buffer();
                return;
            }
        };

        let message = ScreenMessage::builder()
            .title(title)
            .content([content])
            .build()
            .or_else(|error| {
                ScreenMessage::error_builder()
                    .content([error.name()])
                    .build()
            })
            .expect("screen error message must fit the configured display");

        *buffer = *message.buffer();
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BacklightState {
    On,
    Off,
}

pub struct ScreenParamaters {
    pub current_power: Power,
    pub average_power: Power,
    pub daily_cost: Decimal,
    pub daily_energy: Energy,

    pub monthly_cost: Decimal,
    pub monthly_energy: Energy,

    pub yearly_cost: Decimal,
    pub yearly_energy: Energy,
    pub screen_agent_address: Addresses,
}

impl Default for ScreenParamaters {
    fn default() -> Self {
        let default: f32 = -1.0;
        let default_decimal: Decimal =
            Decimal::from_f32(default).expect("This should be a valid negative number");
        Self {
            current_power: Power::new::<watt>(default),
            average_power: Power::new::<watt>(default),
            daily_cost: default_decimal,
            daily_energy: Energy::new::<kilowatt_hour>(default),
            monthly_cost: default_decimal,
            monthly_energy: Energy::new::<kilowatt_hour>(default),
            yearly_cost: default_decimal,
            yearly_energy: Energy::new::<kilowatt_hour>(default),
            screen_agent_address: Addresses::MockScreen,
        }
    }
}

impl ScreenParamaters {
    #[must_use]
    pub fn next<const WIDTH: usize, const HEIGHT: usize>(
        &self,
        current_screen: &ScreenData<WIDTH, HEIGHT>,
    ) -> ScreenData<WIDTH, HEIGHT> {
        let new_screen = match current_screen {
            ScreenData::Instantaneous(_) => ScreenData::Average(self.average_power),
            ScreenData::Average(_) => ScreenData::DailyEnergy(self.daily_energy),
            ScreenData::DailyEnergy(_) => ScreenData::DailyCost(self.daily_cost),
            ScreenData::DailyCost(_) => ScreenData::Monthly(self.monthly_energy),
            ScreenData::Monthly(_) => ScreenData::MonthlyCost(self.monthly_cost),
            ScreenData::MonthlyCost(_) => ScreenData::Yearly(self.yearly_energy),
            ScreenData::Yearly(_) => ScreenData::YearlyCost(self.yearly_cost),
            ScreenData::YearlyCost(_) => ScreenData::Instantaneous(self.current_power),
            _ => ScreenData::Instantaneous(self.current_power),
        };
        #[cfg(feature = "database")]
        self.update_screen_refresh_rate(&new_screen);
        new_screen
    }

    #[must_use]
    pub fn previous<const WIDTH: usize, const HEIGHT: usize>(
        &self,
        current_screen: &ScreenData<WIDTH, HEIGHT>,
    ) -> ScreenData<WIDTH, HEIGHT> {
        let new_screen = match current_screen {
            ScreenData::Instantaneous(_) => ScreenData::YearlyCost(self.yearly_cost),
            ScreenData::Average(_) => ScreenData::Instantaneous(self.current_power),
            ScreenData::DailyEnergy(_) => ScreenData::Average(self.average_power),
            ScreenData::DailyCost(_) => ScreenData::DailyEnergy(self.daily_energy),
            ScreenData::Monthly(_) => ScreenData::DailyCost(self.daily_cost),
            ScreenData::MonthlyCost(_) => ScreenData::Monthly(self.monthly_energy),
            ScreenData::Yearly(_) => ScreenData::MonthlyCost(self.monthly_cost),
            ScreenData::YearlyCost(_) => ScreenData::Yearly(self.yearly_energy),
            _ => ScreenData::Instantaneous(self.current_power),
        };

        #[cfg(feature = "database")]
        self.update_screen_refresh_rate(&new_screen);
        new_screen
    }

    #[cfg(feature = "database")]
    fn update_screen_refresh_rate<const WIDTH: usize, const HEIGHT: usize>(
        &self,
        screen: &ScreenData<WIDTH, HEIGHT>,
    ) {
        const MONTHLY_UPDATE_INTERVAL: Duration = Duration::from_secs(2);
        const YEARLY_UPDATE_INTERVAL: Duration = Duration::from_secs(4);
        const DEFAULT_UPDATE_INTERVAL: Duration = Duration::from_hours(8);
        match screen {
            ScreenData::Monthly(_) | ScreenData::MonthlyCost(_) => {
                self.update_screen_database_refresh_rate(Topic::Monthly, MONTHLY_UPDATE_INTERVAL);
            }
            ScreenData::Yearly(_) | ScreenData::YearlyCost(_) => {
                self.update_screen_database_refresh_rate(Topic::Yearly, YEARLY_UPDATE_INTERVAL);
            }
            _ => {
                // Put it back to default refresh rate for non-database screens to avoid unnecessary database load
                self.update_screen_database_refresh_rate(Topic::Monthly, DEFAULT_UPDATE_INTERVAL);
            }
        }
    }
    #[cfg(feature = "database")]
    fn update_screen_database_refresh_rate(&self, reading: Topic, period: Duration) {
        let message = DatabaseReaderMessage::Subscribe {
            address: self.screen_agent_address,
            period,
            reading,
        };

        // Fire-and-forget so button navigation doesn't stall while waiting for mailbox send.
        tokio::spawn(async move {
            if let Err(err) = postmaster::send(
                Addresses::DatabaseReader,
                Addresses::Core,
                Payloads::DatabaseReader(message),
            )
            .await
            {
                tracing::warn!(error = ?err, "Failed to update screen database refresh rate");
            }
        });
    }
}
