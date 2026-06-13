use rpi_pal::gpio::OutputPin;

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
pub async fn get_pi_screen_config() -> Result<liquid_crystal_screen::Config<OutputPin>, Error> {
    liquid_crystal_screen::Config {
        rs: Gpio::new()?.get(2)?.into_output(),
        en1: Gpio::new()?.get(3)?.into_output(),
        en2: Gpio::new()?.get(4)?.into_output(),
        d1: Gpio::new()?.get(17)?.into_output(),
        d2: Gpio::new()?.get(27)?.into_output(),
        d3: Gpio::new()?.get(22)?.into_output(),
        d4: Gpio::new()?.get(10)?.into_output(),
    }
}
