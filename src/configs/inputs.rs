#[cfg(feature = "terminal-buttons")]
use crate::agents::inputs::{Button, buttons::terminal_command_agent::TerminalButtonConfig};

#[cfg(feature = "terminal-buttons")]
pub fn get_terminal_button_configs() -> TerminalButtonConfig {
    let mut key_map = TerminalButtonConfig::new();
    key_map.insert("a".to_string(), Button::NextScreen);
    key_map.insert("b".to_string(), Button::PreviousScreen);
    key_map
}
