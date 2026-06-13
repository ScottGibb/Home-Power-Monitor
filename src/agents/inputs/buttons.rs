#[cfg(feature = "pi-buttons")]
pub mod gpio_buttons;
pub mod terminal_command_agent;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Button {
    NextScreen,
    PreviousScreen,
    ToggleBacklight,
    TurnOnBacklight,
    TurnOffBacklight,
}
