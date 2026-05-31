use std::path::PathBuf;

#[cfg(feature = "csv")]
use crate::agents::exports::csv_exporter_agent;
#[cfg(feature = "mqtt")]
use crate::agents::exports::mqtt_exporter_agent;

use crate::agents::{
    Addresses,
    inputs::{
        Button,
        buttons::terminal_command_agent::{TerminalButtonConfig, TerminalCommandAgent},
        power_meter_agent,
    },
};
#[cfg(feature = "mock-screen")]
use crate::{
    agents::screen::{
        mock_screen::MockScreen,
        screen_agent,
        ui_display::{ScreenData, UIDisplay},
    },
    database::Database,
};
// Not async thread safe
// #[cfg(feature = "ftdi-screen")]
// use crate::agents::screen::liquid_crystal_screen::{self, LiquidCrystalScreen};
// #[cfg(feature = "ftdi-screen")]
// use ftdi::Device;
// #[cfg(feature = "ftdi-screen")]
// use ftdi_embedded_hal::OutputPin;

use jsy_mk_194_rs::types::Baudrate;
use tracing::info;

pub fn get_terminal_button_configs() -> TerminalButtonConfig {
    let mut key_map = TerminalButtonConfig::new();
    key_map.insert("a".to_string(), Button::NextScreen);
    key_map.insert("b".to_string(), Button::PreviousScreen);
    key_map
}

pub fn get_power_meter_config() -> power_meter_agent::Config {
    let mut receivers = Vec::new();
    #[cfg(feature = "csv")]
    receivers.push(Addresses::CSV);
    #[cfg(feature = "mqtt")]
    receivers.push(Addresses::MQTT);
    #[cfg(feature = "mock-screen")]
    receivers.push(Addresses::Screen);
    #[cfg(feature = "ftdi-screen")]
    receivers.push(Addresses::Screen);
    power_meter_agent::Config {
        serial_port: "/dev/tty.usbserial-0001".to_string(),
        baud_rate: Baudrate::default(),
        period: std::time::Duration::from_secs(1),
        receivers,
    }
}

#[cfg(feature = "csv")]
pub fn get_csv_exporter_config() -> csv_exporter_agent::Config {
    csv_exporter_agent::Config {
        file_path: PathBuf::from("power_readings.csv"),
    }
}

#[cfg(feature = "mqtt")]
pub fn get_mqtt_exporter_config() -> mqtt_exporter_agent::Config {
    mqtt_exporter_agent::Config {
        server_address: "127.0.0.1".to_string(),
        port: 1883,
    }
}
#[cfg(feature = "mock-screen")]
pub async fn get_screen_agent_config() -> screen_agent::Config<MockScreen> {
    let screen = MockScreen::new().await;
    screen_agent::Config {
        screen,
        database: Database {},
    }
}

// Not Async Thread Safe
// #[cfg(feature = "ftdi-screen")]
// pub async fn get_ftdi_screen_agent_config()
// -> screen_agent::Config<LiquidCrystalScreen<OutputPin<Device>>> {
//     const BAUDRATE: u32 = 115200;
//     const DEVICE_VID: u16 = 0x0403;
//     const DEVICE_PID: u16 = 0x6014;
//     info!("Initializing FTDI device...");
//     let device = ftdi::find_by_vid_pid(DEVICE_VID, DEVICE_PID)
//         .interface(ftdi::Interface::A)
//         .open()
//         .unwrap();
//     info!("FTDI device initialized");
//     let hal = match ftdi_embedded_hal::FtHal::init_freq(device, BAUDRATE) {
//         Ok(hal) => hal,
//         Err(e) => panic!("Failed to initialize FTDI HAL: {:?}", e),
//     };
//     let config = liquid_crystal_screen::Config {
//         rs: hal.c0().unwrap(),
//         en1: hal.c1().unwrap(),
//         en2: hal.c2().unwrap(),
//         d1: hal.ad1().unwrap(),
//         d2: hal.ad2().unwrap(),
//         d3: hal.ad3().unwrap(),
//         d4: hal.ad4().unwrap(),
//     };
//     let screen = LiquidCrystalScreen::new(config).await;
//     screen_agent::Config {
//         screen,
//         database: Database {},
//     }
// }
