use home_power_monitor::agents::{
    Addresses,
    inputs::buttons::terminal_command_agent::{TerminalButtonConfig, TerminalCommandHandler},
    screen::{
        screen_agent::{Config, ScreenAgent},
        screens::mock_screen::{MockScreen, SCREEN_HEIGHT, SCREEN_WIDTH},
    },
};
use home_power_monitor::agents::{Payloads, inputs::power_meter_agent::PowerReading};
use home_power_monitor::agents::{inputs::buttons::Button, postmaster};
use home_power_monitor::configs::get_screen_listeners;
use jsy_mk_194_rs::{
    types::{ChannelStatistics, PowerDirection},
    units::{ElectricCurrent, ElectricPotential, Energy, Power, ampere, kilowatt_hour, volt, watt},
};

#[tokio::main]
async fn main() {
    home_power_monitor::init_tracing();

    let mut keymap = TerminalButtonConfig::new();
    keymap.insert("a".to_string(), Button::NextScreen);
    keymap.insert("b".to_string(), Button::PreviousScreen);

    let agent = TerminalCommandHandler {
        keymap: keymap.into_iter().collect(),
        receivers: vec![Addresses::MockScreen],
    };
    tokio::spawn(agent.button_task());

    let screen = MockScreen::new().await;
    postmaster::register_agent!(
        MockScreen,
        ScreenAgent<MockScreen, SCREEN_WIDTH, SCREEN_HEIGHT>,
        Config {
            screen,
            listeners: get_screen_listeners(),
        }
    )
    .unwrap();
    let mut active_power_w = 0.0_f32;
    loop {
        active_power_w = (active_power_w + 10.0) % 3000.0;
        tokio::time::sleep(std::time::Duration::from_secs(1)).await;
        postmaster::send(
            Addresses::MockScreen,
            Addresses::PowerMeter,
            Payloads::PowerReading(PowerReading {
                id: 1,
                timestamp: chrono::Utc::now(),
                reading: ChannelStatistics {
                    voltage: ElectricPotential::new::<volt>(230.0),
                    current: ElectricCurrent::new::<ampere>(active_power_w / 230.0),
                    active_power: Power::new::<watt>(active_power_w),
                    positive_active_energy: Energy::new::<kilowatt_hour>(1.0),
                    negative_active_energy: Energy::new::<kilowatt_hour>(0.0),
                    power_factor: 1.0,
                    power_direction: PowerDirection::Positive,
                },
            }),
        )
        .await
        .unwrap();
    }
}
