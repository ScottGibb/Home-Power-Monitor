use embedded_hal::digital::OutputPin;
use embedded_hal_async::delay::DelayNs;
use liquid_crystal::{
    Async, BusBits, Layout, LiquidCrystal, Parallel,
    SendType::{self, Text},
};

use crate::agents::screen::{
    screen::{Screen, ScreenData, ScreenMessage},
    utils::update_screen_buffer,
};

const SCREEN_WIDTH: u8 = 20;
const SCREEN_HEIGHT: usize = 2;

type LcdInterface<T> = Parallel<T, T, T, T, T, T, T>;

pub struct LiquidCrystalScreen<T, D>
where
    T: OutputPin + Send,
    D: DelayNs + Send,
{
    current_screen: ScreenData,
    interface: LcdInterface<T>,
    delay: D,
    screen_buffer: [[char; SCREEN_WIDTH as usize]; SCREEN_HEIGHT],
    prev_screen_buffer: [[char; SCREEN_WIDTH as usize]; SCREEN_HEIGHT],
}

/// Pin mapping for LCD interface:
/// d1, d2, d3, d4, rs, en1, en2
pub struct Config<T: OutputPin, D: DelayNs> {
    pub rs: T,
    pub en1: T,
    pub en2: T,
    pub d1: T,
    pub d2: T,
    pub d3: T,
    pub d4: T,
    pub delay: D,
}

impl<T, D> LiquidCrystalScreen<T, D>
where
    T: OutputPin + Send,
    D: DelayNs + Send,
{
    pub async fn new(config: Config<T, D>) -> Self {
        // Pin order: d1, d2, d3, d4, rs, en1, en2
        let interface = LcdInterface::new(
            config.d1, config.d2, config.d3, config.d4, config.rs, config.en1, config.en2,
        );

        let mut screen = Self {
            current_screen: ScreenData::Message(ScreenMessage::Custom {
                title: "Initializing...".to_string(),
                content: "".to_string(),
            }),
            interface,
            delay: config.delay,
            screen_buffer: [[' '; SCREEN_WIDTH as usize]; SCREEN_HEIGHT],
            prev_screen_buffer: [[' '; SCREEN_WIDTH as usize]; SCREEN_HEIGHT],
        };
        // Show initialization message
        screen
            .update_display(ScreenData::Message(ScreenMessage::Custom {
                title: "Initializing...".to_string(),
                content: "".to_string(),
            }))
            .await;

        screen
    }
}

impl<T, D> Screen for LiquidCrystalScreen<T, D>
where
    T: OutputPin + Send,
    D: DelayNs + Send,
{
    async fn update_display(&mut self, screen_data: ScreenData) {
        update_screen_buffer(&screen_data, &mut self.screen_buffer);
        let mut changed = false;
        for row in 0..SCREEN_HEIGHT {
            for col in 0..SCREEN_WIDTH as usize {
                if self.screen_buffer[row][col] != self.prev_screen_buffer[row][col] {
                    changed = true;
                    break;
                }
            }
            if changed {
                break;
            }
        }
        if changed {
            self.write_to_screen_buffer().await;
            self.prev_screen_buffer = self.screen_buffer;
        }
        self.current_screen = screen_data;
    }

    fn get_current_screen(&self) -> ScreenData {
        self.current_screen.clone()
    }
}

impl<T, D> LiquidCrystalScreen<T, D>
where
    T: OutputPin + Send,
    D: DelayNs + Send,
{
    async fn write_to_screen_buffer(&mut self) {
        let layout: Layout<SCREEN_WIDTH, SCREEN_HEIGHT> = Layout {
            addrs: [0x80, 0xC0],
        };
        let mut lcd = LiquidCrystal::new(&mut self.interface, BusBits::Bus4Bits, layout).asynch();
        // Add error handling for begin
        lcd.begin(&mut self.delay).await;

        for row in 0..SCREEN_HEIGHT {
            for col in 0..SCREEN_WIDTH as usize {
                let new_char = self.screen_buffer[row][col];
                let old_char = self.prev_screen_buffer[row][col];
                if new_char != old_char {
                    // Move cursor and write only the changed character
                    lcd.set_cursor(&mut self.delay, col as usize, row as u8)
                        .await;
                    lcd.write(&mut self.delay, SendType::Text(&new_char.to_string()))
                        .await;
                }
            }
        }
    }
}
