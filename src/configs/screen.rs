#[cfg(feature = "pi-screen")]
use rpi_pal::gpio::Error;
#[cfg(feature = "pi-screen")]
use rpi_pal::gpio::OutputPin;

#[cfg(feature = "pi-screen")]
use crate::agents::screen::{self, screens::liquid_crystal_screen::LiquidCrystalScreen};
use crate::agents::screen::{
    screen_agent,
    screens::{liquid_crystal_screen, mock_screen::MockScreen},
};

pub async fn get_mock_screen_agent_config() -> screen_agent::Config<MockScreen> {
    use crate::agents::screen::{screen_agent, screens::mock_screen::MockScreen};

    let screen = MockScreen::new().await;
    screen_agent::Config { screen }
}
#[cfg(feature = "pi-screen")]
pub async fn get_pi_screen_config()
-> Result<screen_agent::Config<LiquidCrystalScreen<OutputPin>>, Error> {
    use rpi_pal::gpio::Gpio;

    let lcd_config = liquid_crystal_screen::Config {
        rs: Gpio::new()?.get(2)?.into_output(),
        en1: Gpio::new()?.get(3)?.into_output(),
        en2: Gpio::new()?.get(4)?.into_output(),
        d1: Gpio::new()?.get(17)?.into_output(),
        d2: Gpio::new()?.get(27)?.into_output(),
        d3: Gpio::new()?.get(22)?.into_output(),
        d4: Gpio::new()?.get(10)?.into_output(),
        backlight: Gpio::new()?.get(8)?.into_output(),
    };
    Ok(screen_agent::Config {
        screen: LiquidCrystalScreen::new(lcd_config).await,
    })
}
