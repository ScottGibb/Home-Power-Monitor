pub mod buttons;
#[cfg(feature = "database")]
pub mod database_reader_agent;
pub mod mock_power_meter_agent;
pub mod power_meter_agent;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Button {
    NextScreen,
    PreviousScreen,
}
