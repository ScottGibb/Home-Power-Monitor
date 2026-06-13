use embedded_hal::digital::OutputPin;
use embedded_hal_async::delay::DelayNs;
use liquid_crystal::{
    Async, BusBits, Layout, LiquidCrystal, Parallel,
    SendType::{self, Text},
};
use tracing::trace;

use crate::agents::screen::{
    screens::delays::AsyncDelay,
    ui_display::{ScreenData, ScreenMessage, UIDisplay},
    utils::update_screen_buffer,
};

const SCREEN_WIDTH: u8 = 16;
const SCREEN_HEIGHT: usize = 2;

pub type LcdInterface<T> = Parallel<T, T, T, T, T, T, T>;

pub struct LiquidCrystalScreen<T>
where
    T: OutputPin,
{
    current_screen: ScreenData,
    interface: LcdInterface<T>,
    screen_buffer: [[char; SCREEN_WIDTH as usize]; SCREEN_HEIGHT],
    prev_screen_buffer: [[char; SCREEN_WIDTH as usize]; SCREEN_HEIGHT],
}

/// Pin mapping for LCD interface:
/// d1, d2, d3, d4, rs, en1, en2
pub struct Config<T: OutputPin> {
    pub rs: T,
    pub en1: T,
    pub en2: T,
    pub d1: T,
    pub d2: T,
    pub d3: T,
    pub d4: T,
}

impl<T> LiquidCrystalScreen<T>
where
    T: OutputPin,
{
    pub async fn new(config: Config<T>) -> Self {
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

impl<T> UIDisplay for LiquidCrystalScreen<T>
where
    T: OutputPin,
{
    async fn update_display(&mut self, screen_data: ScreenData) {
        update_screen_buffer(&screen_data, &mut self.screen_buffer);
        if self.screen_buffer != self.prev_screen_buffer {
            self.write_to_screen_buffer().await;
            self.prev_screen_buffer = self.screen_buffer;
        }
        self.current_screen = screen_data;
    }

    fn get_current_screen(&self) -> ScreenData {
        self.current_screen.clone()
    }
}

impl<T> LiquidCrystalScreen<T>
where
    T: OutputPin,
{
    async fn write_to_screen_buffer(&mut self) {
        let layout: Layout<SCREEN_WIDTH, SCREEN_HEIGHT> = Layout {
            addrs: [0x80, 0xC0],
        };
        let mut lcd = LiquidCrystal::new(&mut self.interface, BusBits::Bus4Bits, layout).asynch();
        // Add error handling for begin
        let mut delay = AsyncDelay;
        lcd.begin(&mut delay).await;
        lcd.enable_cursor();

        for row in 0..SCREEN_HEIGHT {
            let mut row_count = 0;
            for col in 0..SCREEN_WIDTH as usize {
                let new_char = self.screen_buffer[row][col];
                let old_char = self.prev_screen_buffer[row][col];
                if new_char != old_char {
                    row_count += 1;
                } else {
                    if row_count > 0 {
                        let start_col = col - row_count;
                        let text: String = self.screen_buffer[row][start_col..col].iter().collect();
                        trace!(
                            "Updating row {} from col {} to col {} with text: {}",
                            row,
                            start_col,
                            col - 1,
                            text
                        );
                        lcd.set_cursor(&mut delay, row, start_col as u8).await;
                        lcd.write(&mut delay, Text(&text)).await;
                        row_count = 0;
                    }
                }
            }
        }
    }
}
