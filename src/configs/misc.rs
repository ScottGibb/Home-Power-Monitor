use std::time::Duration;

use crate::{
    Addresses,
    agents::{backlight_timer, watch_dog_agent},
};

pub fn get_backlight_timer_config() -> backlight_timer::Config {
    let mut screens: Vec<Addresses> = vec![];
    #[cfg(feature = "ftdi-screen")]
    screens.push(Addresses::FtdiScreen);

    #[cfg(feature = "pi-screen")]
    screens.push(Addresses::PiScreen);

    backlight_timer::Config {
        screen_addresses: screens,
        screen_timeout: Duration::from_mins(2),
    }
}
