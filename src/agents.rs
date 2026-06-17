pub mod backlight_timer;
pub mod calculators;
pub mod debug_agent;
pub mod exports;
pub mod inputs;
pub mod screen;
pub mod watch_dog_agent;

use jsy_mk_194_rs::units::{Energy, Power};
use post_haste::init_postmaster;

use crate::agents::{
    calculators::{accumalator_agent::AccumulatedEnergyUpdate, cost_agent::CostMessage},
    inputs::{
        buttons::Button, database_reader_agent::DatabaseReaderMessage,
        power_meter_agent::PowerReading,
    },
    screen::ui_display::ScreenMessage,
    watch_dog_agent::TimerMessage,
};

#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
#[post_haste::payloads]
pub enum Payloads {
    ButtonPressed(Button),
    PowerReading(PowerReading),
    ScreenUpdate(ScreenMessage),
    AveragePowerUpdate(Power),
    AccumalatedEnergyUpdate(AccumulatedEnergyUpdate),
    DatabaseReader(DatabaseReaderMessage),
    CostUpdate(CostMessage),
    WatchDogMessage(TimerMessage),
}

#[derive(Debug, Clone, Copy, PartialEq, Hash, Eq)]
#[non_exhaustive]
#[post_haste::addresses]
pub enum Addresses {
    Core,
    DebugAgent,
    Button,
    PowerMeter,
    CSV,
    Database,
    MQTT,
    FtdiScreen,
    MockScreen,
    PiScreen,
    AverageAgent,
    Accumalator,
    CostAgent,
    DatabaseReader,
    WatchDog,
    BackLightTimer,
}

init_postmaster!();
