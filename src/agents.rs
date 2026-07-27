pub mod calculators;
pub mod debug_agent;
pub mod exports;
pub mod http_agent;
pub mod inputs;
pub mod screen;

use jsy_mk_194_rs::units::{Energy, Power};
use post_haste::init_postmaster;

use crate::agents::{
    calculators::{accumalator_agent::AccumulatedEnergyUpdate, cost_agent::CostMessage},
    inputs::{
        buttons::Button, database_reader_agent::DatabaseReaderMessage,
        power_meter_agent::PowerReading,
    },
    screen::{screen_message::ScreenMessage, screen_watchdog::TimerMessage},
};

const SCREEN_WIDTH: usize = 16;
const SCREEN_HEIGHT: usize = 2;

#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
#[post_haste::payloads]
pub enum Payloads {
    ButtonPressed(Button),
    PowerReading(PowerReading),
    ScreenUpdate(ScreenMessage<SCREEN_WIDTH, SCREEN_HEIGHT>),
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
    ScreenWatchDog,
    HttpAgent,
}

init_postmaster!();
