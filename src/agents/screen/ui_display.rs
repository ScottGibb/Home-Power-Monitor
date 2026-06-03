use jsy_mk_194_rs::units::{Energy, Power, kilowatt_hour, watt};
use rust_decimal::Decimal;

pub trait UIDisplay {
    fn update_display(&mut self, screen_data: ScreenData) -> impl std::future::Future<Output = ()>;
    fn get_current_screen(&self) -> ScreenData;
}

#[derive(Debug, Clone, PartialEq)]
pub enum ScreenData {
    // The current running average of power being used
    Average(Power),
    // The current instantaneous power being used
    Instantaneous(Power),
    // The total energy used for the current day and the current power
    DailyEnergy(Energy),
    // The total cost for the day
    DailyCost(Decimal),
    // The total energy used for the month, which includes daily average, highest day and the current total
    Monthly(Energy),
    // The total energy used for the year
    Yearly(Energy),
    Message(ScreenMessage),
}

#[derive(Debug, Clone, PartialEq)]
pub enum ScreenMessage {
    Custom { title: String, content: String },
    Error(String),
}
