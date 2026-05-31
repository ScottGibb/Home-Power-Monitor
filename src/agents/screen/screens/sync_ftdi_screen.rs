use ftdi::Device;
use liquid_crystal::{BusBits, Layout, LiquidCrystal, SendType};

use crate::{
    agents::screen::{
        ftdi_screen_agent::{SCREEN_HEIGHT, SCREEN_WIDTH},
        screens::{LcdInterface, delays::SyncDelay},
        ui_display::ScreenData,
        utils::update_screen_buffer,
    },
    postmaster,
};

pub struct FtdiScreen {
    interface: LcdInterface<ftdi_embedded_hal::OutputPin<Device>>,
    screen_buffer: [[char; SCREEN_WIDTH as usize]; SCREEN_HEIGHT],
    next_screen_buffer: [[char; SCREEN_WIDTH as usize]; SCREEN_HEIGHT],
}

impl Default for FtdiScreen {
    fn default() -> Self {
        Self::new()
    }
}

impl FtdiScreen {
    pub fn new() -> Self {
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
        let interface = LcdInterface::new(
            hal.ad1().unwrap(),
            hal.ad2().unwrap(),
            hal.ad3().unwrap(),
            hal.ad4().unwrap(),
            hal.c0().unwrap(),
            hal.c1().unwrap(),
            hal.c2().unwrap(),
        );
        Self {
            interface,
            screen_buffer: [[' '; SCREEN_WIDTH as usize]; SCREEN_HEIGHT],
            next_screen_buffer: [[' '; SCREEN_WIDTH as usize]; SCREEN_HEIGHT],
        }
    }
    pub fn update_display(&mut self, screen_data: ScreenData) {
        let layout: Layout<SCREEN_WIDTH, SCREEN_HEIGHT> = Layout {
            addrs: [0x80, 0xC0],
        };
        let mut lcd = LiquidCrystal::new(&mut self.interface, BusBits::Bus4Bits, layout);
        let mut delay = SyncDelay;
        lcd.begin(&mut delay);

        update_screen_buffer(&screen_data, &mut self.screen_buffer);

        lcd.set_cursor(&mut delay, 0, 0);
        lcd.write(
            &mut delay,
            SendType::Text(&self.screen_buffer[0].iter().collect::<String>()),
        );

        lcd.set_cursor(&mut delay, 1, 0);
        lcd.write(
            &mut delay,
            SendType::Text(&self.screen_buffer[1].iter().collect::<String>()),
        );

        self.next_screen_buffer = self.screen_buffer;
    }
}
