use ftdi::Device;
use ftdi_embedded_hal::OutputPin;
use tracing::warn;

use crate::agents::screen::{
    screens::liquid_crystal_screen::{Config, LiquidCrystalScreen},
    ui_display::{self, BacklightState, ScreenData, UIDisplay},
};

pub struct FtdiScreen {
    screen: LiquidCrystalScreen<OutputPin<Device>>,
}

pub const SCREEN_WIDTH: usize = 16;
pub const SCREEN_HEIGHT: usize = 2;

impl FtdiScreen {
    pub async fn new(config: Config<OutputPin<Device>>) -> Self {
        Self {
            screen: LiquidCrystalScreen::new(config)
                .await
                .expect("Failed to set up screen"),
        }
    }
}

impl UIDisplay<SCREEN_WIDTH, SCREEN_HEIGHT> for FtdiScreen {
    async fn update_display(&mut self, screen_data: ScreenData<SCREEN_WIDTH, SCREEN_HEIGHT>) {
        self.screen.update_display(screen_data).await;
    }

    fn set_backlight_state(&mut self, state: BacklightState) -> Result<(), ui_display::Error> {
        match self.screen.set_backlight_state(state) {
            Ok(()) => {}
            Err(e) => {
                warn!("Failed to set backlight state: {:?}", e);
            }
        }
        Ok(())
    }

    fn get_current_screen(&self) -> ScreenData<SCREEN_WIDTH, SCREEN_HEIGHT> {
        self.screen.get_current_screen()
    }

    fn toggle_backlight(&mut self) -> Result<(), ui_display::Error> {
        match self.screen.toggle_backlight() {
            Ok(()) => {}
            Err(e) => {
                warn!("Failed to toggle backlight state: {:?}", e);
            }
        }
        Ok(())
    }

    fn get_backlight_state(&self) -> Result<BacklightState, ui_display::Error> {
        self.screen.get_backlight_state()
    }
}
