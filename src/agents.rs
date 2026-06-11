pub mod calculators;
pub mod debug_agent;
pub mod exports;
pub mod inputs;
pub mod screen;

use jsy_mk_194_rs::units::{Energy, Power};

use crate::agents::{
    calculators::{
        accumalator_agent::AccumulatedEnergyUpdate, database_reader_agent::DatabaseReaderMessage,
    },
    inputs::{Button, power_meter_agent::PowerReading},
    screen::ui_display::ScreenMessage,
};

#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum Payloads {
    ButtonPressed(Button),
    PowerReading(PowerReading),
    ScreenUpdate(ScreenMessage),
    AveragePowerUpdate(Power),
    AccumalatedEnergyUpdate(AccumulatedEnergyUpdate),
    DatabaseReader(DatabaseReaderMessage),
}

#[derive(Debug, Clone, Copy, PartialEq, Hash, Eq)]
#[non_exhaustive]
pub enum Addresses {
    Core,
    DebugAgent,
    Button,
    PowerMeter,
    CSV,
    Database,
    MQTT,
    Screen,
    AverageAgent,
    Accumalator,
    DatabaseReader,
}
