use embedded_hal::digital::{OutputPin, PinState};
use embedded_hal_async::delay::DelayNs;
use liquid_crystal::{
    Async, BusBits, Layout, LiquidCrystal, Parallel,
    SendType::{self, Text},
};
use tracing::{trace, warn};

use crate::agents::screen::{
    screen_message::ScreenMessage,
    screens::delays::AsyncDelay,
    ui_display::{BacklightState, Error, ScreenData, UIDisplay},
};

pub const SCREEN_WIDTH: u8 = 16;
pub const SCREEN_HEIGHT: usize = 2;

pub type LcdInterface<T> = Parallel<T, T, T, T, T, T, T>;

pub struct LiquidCrystalScreen<T>
where
    T: OutputPin,
{
    current_screen: ScreenData<{ SCREEN_WIDTH as usize }, SCREEN_HEIGHT>,
    interface: LcdInterface<T>,
    backlight: T,
    backlight_state: BacklightState,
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
    pub backlight: T,
}

impl<T> LiquidCrystalScreen<T>
where
    T: OutputPin,
{
    pub async fn new(config: Config<T>) -> Result<Self, Error> {
        // Pin order: d1, d2, d3, d4, rs, en1, en2
        let interface = LcdInterface::new(
            config.d1, config.d2, config.d3, config.d4, config.rs, config.en1, config.en2,
        );

        let mut screen = Self {
            current_screen: ScreenData::Message(
                ScreenMessage::builder()
                    .title("Initializing...")
                    .content([""])
                    .build()
                    .expect("initialization message must fit the display"),
            ),
            interface,
            screen_buffer: [[' '; SCREEN_WIDTH as usize]; SCREEN_HEIGHT],
            prev_screen_buffer: [[' '; SCREEN_WIDTH as usize]; SCREEN_HEIGHT],
            backlight: config.backlight,
            backlight_state: BacklightState::Off,
        };
        screen.set_backlight_state(BacklightState::Off)?;
        screen.initialize_display().await?;
        // Show initialization message
        screen
            .update_display(ScreenData::Message(
                ScreenMessage::builder()
                    .title("Initializing...")
                    .content([""])
                    .build()
                    .expect("initialization message must fit the display"),
            ))
            .await;

        Ok(screen)
    }
}

impl<T> UIDisplay<{ SCREEN_WIDTH as usize }, SCREEN_HEIGHT> for LiquidCrystalScreen<T>
where
    T: OutputPin,
{
    async fn update_display(
        &mut self,
        screen_data: ScreenData<{ SCREEN_WIDTH as usize }, SCREEN_HEIGHT>,
    ) {
        screen_data.update_screen_buffer(&mut self.screen_buffer);
        if self.screen_buffer != self.prev_screen_buffer {
            self.write_to_screen_buffer().await;
            self.prev_screen_buffer = self.screen_buffer;
        }
        self.current_screen = screen_data;
    }

    fn get_current_screen(&self) -> ScreenData<{ SCREEN_WIDTH as usize }, SCREEN_HEIGHT> {
        self.current_screen.clone()
    }

    fn toggle_backlight(&mut self) -> Result<(), Error> {
        match self.backlight_state {
            BacklightState::On => self.set_backlight_state(BacklightState::Off),
            BacklightState::Off => self.set_backlight_state(BacklightState::On),
        }
    }

    fn get_backlight_state(&self) -> Result<BacklightState, Error> {
        Ok(self.backlight_state.clone())
    }

    fn set_backlight_state(&mut self, state: BacklightState) -> Result<(), Error> {
        if matches!(
            self.backlight.set_state(match state {
                BacklightState::On => PinState::High,
                BacklightState::Off => PinState::Low,
            }),
            Ok(())
        ) {
            self.backlight_state = state;
            Ok(())
        } else {
            warn!("Failed to set backlight state");
            Err(Error::BacklightError)
        }
    }
}

impl<T> LiquidCrystalScreen<T>
where
    T: OutputPin,
{
    async fn initialize_display(&mut self) -> Result<(), Error> {
        let layout: Layout<SCREEN_WIDTH, SCREEN_HEIGHT> = Layout {
            addrs: [0x80, 0xC0],
        };
        let mut lcd = LiquidCrystal::new(&mut self.interface, BusBits::Bus4Bits, layout).asynch();
        let mut delay = AsyncDelay;
        lcd.begin(&mut delay).await;
        lcd.update_config(&mut delay).await;
        self.set_backlight_state(BacklightState::On)?;
        Ok(())
    }

    #[allow(clippy::type_complexity)]
    async fn write_substring(
        lcd: &mut LiquidCrystal<'_, Parallel<T, T, T, T, T, T, T>, 16, 2, Async>,
        delay: &mut AsyncDelay,
        row: usize,
        start_col: usize,
        text: &str,
    ) {
        lcd.set_cursor(
            delay,
            row,
            u8::try_from(start_col).expect("This should always convert to u8"),
        )
        .await;
        lcd.write(delay, Text(text)).await;
    }

    async fn write_to_screen_buffer(&mut self) {
        let layout: Layout<SCREEN_WIDTH, SCREEN_HEIGHT> = Layout {
            addrs: [0x80, 0xC0],
        };
        let mut lcd = LiquidCrystal::new(&mut self.interface, BusBits::Bus4Bits, layout).asynch();
        let mut delay = AsyncDelay;

        for row in 0..SCREEN_HEIGHT {
            let mut row_count = 0;
            for col in 0..SCREEN_WIDTH as usize {
                let new_char = self.screen_buffer[row][col];
                let old_char = self.prev_screen_buffer[row][col];
                if new_char == old_char {
                    if row_count > 0 {
                        let start_col = col - row_count;
                        let text: String = self.screen_buffer[row][start_col..col].iter().collect();
                        Self::write_substring(&mut lcd, &mut delay, row, start_col, &text).await;
                        row_count = 0;
                    }
                } else {
                    row_count += 1;
                }
            }
            // Make sure to get final run if needed
            if row_count > 0 {
                let start_col = SCREEN_WIDTH as usize - row_count;
                let text: String = self.screen_buffer[row][start_col..SCREEN_WIDTH as usize]
                    .iter()
                    .collect();

                Self::write_substring(&mut lcd, &mut delay, row, start_col, &text).await;
            }
        }
    }
}
