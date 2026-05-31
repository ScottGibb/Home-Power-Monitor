//! Minimal example: HD44780 LCD with FT232H breakout using liquid_crystal crate
//
// Wiring:
// - Vss -> GND
// - Vdd -> 5V
// - V0  -> Pot (contrast)
// - RS  -> FT232H D0
// - RW  -> GND
// - EN1 -> FT232H D1
// - EN2 -> FT232H D2 (if dual-controller)
// - D4  -> FT232H D3
// - D5  -> FT232H D4
// - D6  -> FT232H D5
// - D7  -> FT232H D6
// - A   -> 5V (backlight)
// - K   -> GND
#[cfg(not(feature = "ftdi-screen"))]
fn main() {
    panic!(
        "This example requires the 'ftdi-screen' feature to be enabled. Please run with '--features ftdi-screen'."
    );
}

#[cfg(all(feature = "ftdi-screen"))]
#[tokio::main]
async fn main() {
    use home_power_monitor::agents::screen::screens::delays::AsyncDelay;
    use liquid_crystal::Commands::{Clear, MoveLine2};
    use liquid_crystal::SendType::{Command, Text};
    use liquid_crystal::{BusBits, Layout, LiquidCrystal, Parallel};

    use tracing::info;
    home_power_monitor::init_tracing();
    const BAUDRATE: u32 = 115200;
    const DEVICE_VID: u16 = 0x0403;
    const DEVICE_PID: u16 = 0x6014;
    info!("Initializing FTDI device...");
    let device = ftdi::find_by_vid_pid(DEVICE_VID, DEVICE_PID)
        .interface(ftdi::Interface::A)
        .open()
        .unwrap();
    info!("FTDI device initialized");
    let hal = match ftdi_embedded_hal::FtHal::init_freq(device, BAUDRATE) {
        Ok(hal) => hal,
        Err(e) => panic!("Failed to initialize FTDI HAL: {:?}", e),
    };

    let mut interface = Parallel::new(
        hal.ad1().unwrap(),
        hal.ad2().unwrap(),
        hal.ad3().unwrap(),
        hal.ad4().unwrap(),
        hal.c0().unwrap(),
        hal.c1().unwrap(),
        hal.c2().unwrap(),
    );

    let layout: Layout<16, 2> = Layout {
        addrs: [0x80, 0xC0],
    };
    let lcd = LiquidCrystal::new(&mut interface, BusBits::Bus4Bits, layout);
    let mut lcd = lcd.asynch();
    let mut delay = AsyncDelay;
    lcd.begin(&mut delay).await;
    loop {
        info!("Writing to LCD...");
        lcd.write(&mut delay, Command(Clear))
            .await
            .write(&mut delay, Text("hello World 1!"))
            .await
            .write(&mut delay, Command(MoveLine2))
            .await
            .write(&mut delay, Text("hello World 2!"))
            .await;

        tokio::time::sleep(tokio::time::Duration::from_secs(1)).await;
    }
}
