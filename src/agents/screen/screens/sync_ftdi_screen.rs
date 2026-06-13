use ftdi::Device;
use ftdi_embedded_hal::OutputPin;
use tracing::warn;

use crate::agents::screen::{
    screens::liquid_crystal_screen::{Config as LiquidCrystalConfig, LiquidCrystalScreen},
    ui_display::{BacklightState, ScreenData, UIDisplay},
};

pub struct FtdiScreen {
    screen: LiquidCrystalScreen<OutputPin<Device>>,
}

#[derive(Debug, Clone)]
pub enum FtdiMessage {
    UpdateDisplay(ScreenData),
    SetBacklightState(BacklightState),
}
impl FtdiScreen {
    pub async fn new() -> Self {
        const BAUDRATE: u32 = 115200;
        const DEVICE_VID: u16 = 0x0403;
        const DEVICE_PID: u16 = 0x6014;
        let device = ftdi::find_by_vid_pid(DEVICE_VID, DEVICE_PID)
            .interface(ftdi::Interface::A)
            .open()
            .unwrap();
        let hal = match ftdi_embedded_hal::FtHal::init_freq(device, BAUDRATE) {
            Ok(hal) => hal,
            Err(e) => panic!("Failed to initialize FTDI HAL: {:?}", e),
        };
        let config = LiquidCrystalConfig {
            rs: hal.c0().unwrap(),
            en1: hal.c1().unwrap(),
            en2: hal.c2().unwrap(),
            d1: hal.ad1().unwrap(),
            d2: hal.ad2().unwrap(),
            d3: hal.ad3().unwrap(),
            d4: hal.ad4().unwrap(),
            backlight: hal.c3().unwrap(),
        };

        Self {
            screen: LiquidCrystalScreen::new(config)
                .await
                .expect("Failed to set up screen"),
        }
    }

    pub async fn update_display(&mut self, screen_data: ScreenData) {
        self.screen.update_display(screen_data).await;
    }

    pub fn set_backlight_state(&mut self, state: BacklightState) {
        match self.screen.set_backlight_state(state) {
            Ok(_) => {}
            Err(e) => {
                warn!("Failed to set backlight state: {:?}", e);
            }
        }
    }
    pub fn set_backlight_on(&mut self) {
        self.set_backlight_state(BacklightState::On);
    }
    pub fn set_backlight_off(&mut self) {
        self.set_backlight_state(BacklightState::Off);
    }
}
