use jsy_mk_194_rs::units::{kilowatt, kilowatt_hour, watt};
use tracing::info;

use crate::agents::screen::{
    screen_message::ScreenMessage,
    ui_display::{BacklightState, Error, ScreenData, UIDisplay},
};
use std::io::{self, Write};

pub const SCREEN_WIDTH: usize = 16;
pub const SCREEN_HEIGHT: usize = 2;
pub struct MockScreen {
    current_screen: ScreenData<SCREEN_WIDTH, SCREEN_HEIGHT>,
    terminal_initialized: bool,
    screen_buffer: [[char; SCREEN_WIDTH]; SCREEN_HEIGHT],
}

impl MockScreen {
    pub async fn new() -> Self {
        let mut screen = Self {
            current_screen: ScreenData::Message(
                ScreenMessage::error_builder()
                    .content(["No data yet"])
                    .build()
                    .expect("default error message must fit the display"),
            ),
            terminal_initialized: false,
            screen_buffer: [[' '; SCREEN_WIDTH]; SCREEN_HEIGHT],
        };
        screen
            .update_display(ScreenData::Message(
                ScreenMessage::error_builder()
                    .content(["No data yet"])
                    .build()
                    .expect("default error message must fit the display"),
            ))
            .await;
        screen
    }
}

impl Drop for MockScreen {
    fn drop(&mut self) {
        // Restore cursor and leave alternate screen buffer when the app exits.
        print!("\x1b[?25h\x1b[?1049l");
        let _ = io::stdout().flush();
    }
}

impl UIDisplay<SCREEN_WIDTH, SCREEN_HEIGHT> for MockScreen {
    async fn update_display(&mut self, screen_data: ScreenData<SCREEN_WIDTH, SCREEN_HEIGHT>) -> () {
        screen_data.update_screen_buffer(&mut self.screen_buffer);
        self.write_to_screen_buffer();
        self.current_screen = screen_data;
    }

    fn get_current_screen(&self) -> ScreenData<SCREEN_WIDTH, SCREEN_HEIGHT> {
        self.current_screen.clone()
    }

    fn toggle_backlight(&mut self) -> Result<(), Error> {
        Err(Error::BacklightError)
    }

    fn get_backlight_state(&self) -> Result<BacklightState, Error> {
        Ok(BacklightState::On)
    }

    fn set_backlight_state(&mut self, _state: BacklightState) -> Result<(), Error> {
        Err(Error::BacklightError)
    }
}

impl MockScreen {
    fn write_to_screen_buffer(&mut self) {
        if !self.terminal_initialized {
            // Enter alternate screen and hide cursor for a clean app-owned surface.
            print!("\x1b[?1049h\x1b[2J\x1b[H\x1b[?25l");
            self.terminal_initialized = true;
        }

        // Redraw entire app surface each frame.
        print!("\x1b[2J\x1b[H");
        for _ in 0..(SCREEN_WIDTH + 2) {
            print!("-");
        }
        println!();
        for row in 0..SCREEN_HEIGHT {
            let row_string: String = self.screen_buffer[row].iter().collect();
            println!("|{}|", row_string);
        }
        for _ in 0..(SCREEN_WIDTH + 2) {
            print!("-");
        }
        println!();

        let _ = io::stdout().flush();
    }
}
