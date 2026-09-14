use ftdi::Device;
use ftdi_embedded_hal::OutputPin as FtdiOutputPin;

#[cfg(feature = "pi-screen")]
use rpi_pal::gpio::Error;
#[cfg(feature = "pi-screen")]
use rpi_pal::gpio::OutputPin;

use crate::agents::Addresses;
use crate::agents::screen::screen_agent;
use crate::agents::screen::screen_watchdog;
use crate::agents::screen::screens::liquid_crystal_screen::Config;
#[cfg(feature = "pi-screen")]
use crate::agents::screen::screens::liquid_crystal_screen::LiquidCrystalScreen;
use crate::agents::screen::screens::{liquid_crystal_screen, mock_screen::MockScreen};

#[must_use]
pub fn get_screen_listeners() -> Vec<Addresses> {
    vec![
        #[cfg(feature = "http")]
        Addresses::HttpAgent,
    ]
}

pub async fn get_mock_screen_agent_config() -> screen_agent::StandardScreenConfig<MockScreen> {
    let screen = MockScreen::new().await;
    screen_agent::Config {
        screen,
        listeners: get_screen_listeners(),
    }
}

#[cfg(feature = "pi-screen")]
pub async fn get_pi_screen_config()
-> Result<screen_agent::StandardScreenConfig<LiquidCrystalScreen<OutputPin>>, Error> {
    use rpi_pal::gpio::Gpio;
    #[derive(Debug, serde::Deserialize)]
    struct GpioScreenConfig {
        #[serde(rename = "screen_reset_pin")]
        reset_pin: u8,
        #[serde(rename = "screen_enable1_pin")]
        enable1_pin: u8,
        #[serde(rename = "screen_enable2_pin")]
        enable2_pin: u8,
        #[serde(rename = "screen_data1_pin")]
        data1_pin: u8,
        #[serde(rename = "screen_data2_pin")]
        data2_pin: u8,
        #[serde(rename = "screen_data3_pin")]
        data3_pin: u8,
        #[serde(rename = "screen_data4_pin")]
        data4_pin: u8,
        #[serde(rename = "screen_backlight_pin")]
        backlight_pin: u8,
    }
    let config: GpioScreenConfig =
        envy::from_env().expect("Failed to parse GPIO screen config from environment");

    let lcd_config = liquid_crystal_screen::Config {
        rs: Gpio::new()?.get(config.reset_pin)?.into_output(),
        en1: Gpio::new()?.get(config.enable1_pin)?.into_output(),
        en2: Gpio::new()?.get(config.enable2_pin)?.into_output(),
        d1: Gpio::new()?.get(config.data1_pin)?.into_output(),
        d2: Gpio::new()?.get(config.data2_pin)?.into_output(),
        d3: Gpio::new()?.get(config.data3_pin)?.into_output(),
        d4: Gpio::new()?.get(config.data4_pin)?.into_output(),
        backlight: Gpio::new()?.get(config.backlight_pin)?.into_output(),
    };
    Ok(screen_agent::Config {
        screen: LiquidCrystalScreen::new(lcd_config)
            .await
            .expect("Failed to setup"),
        listeners: get_screen_listeners(),
    })
}

#[must_use]
pub fn get_ftdi_screen_config() -> liquid_crystal_screen::Config<FtdiOutputPin<Device>> {
    const BAUDRATE: u32 = 115_200;
    const DEVICE_VID: u16 = 0x0403;
    const DEVICE_PID: u16 = 0x6014;
    let device = ftdi::find_by_vid_pid(DEVICE_VID, DEVICE_PID)
        .interface(ftdi::Interface::A)
        .open()
        .expect(" Should not fail to acwuire FT232H Device");
    let hal = match ftdi_embedded_hal::FtHal::init_freq(device, BAUDRATE) {
        Ok(hal) => hal,
        Err(e) => panic!("Failed to initialize FTDI HAL: {e:?}"),
    };

    let error_string = "Should not fail to acquire Hal hardware";
    liquid_crystal_screen::Config {
        rs: hal.c0().expect(error_string),
        en1: hal.c1().expect(error_string),
        en2: hal.c2().expect(error_string),
        d1: hal.ad1().expect(error_string),
        d2: hal.ad2().expect(error_string),
        d3: hal.ad3().expect(error_string),
        d4: hal.ad4().expect(error_string),
        backlight: hal.c3().expect(error_string),
    }
}

#[must_use]
pub fn get_screen_watchdog_config() -> screen_watchdog::Config {
    let screens = vec![
        #[cfg(all(feature = "presence", feature = "mqtt"))]
        Addresses::MQTT,
        #[cfg(feature = "mock-screen")]
        Addresses::MockScreen,
        #[cfg(feature = "ftdi-screen")]
        Addresses::FtdiScreen,
        #[cfg(feature = "pi-screen")]
        Addresses::PiScreen,
    ];
    let mut config = envy::from_env::<screen_watchdog::Config>()
        .expect("Failed to parse screen watchdog config from environment");
    config.screens = screens;
    config
}
