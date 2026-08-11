#[cfg(feature = "pi-buttons")]
pub mod gpio_buttons;
pub mod terminal_command_agent;

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Button {
    NextScreen,
    PreviousScreen,
    ToggleBacklight,
    TurnOnBacklight,
    TurnOffBacklight,
}
