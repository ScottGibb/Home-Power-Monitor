#[cfg(not(all(feature = "terminal-buttons", feature = "mock-screen")))]
fn main() {
    panic!(
        "This example requires the 'terminal-buttons' or 'mock-screen' feature to be enabled. Please run with '--features terminal-buttons' or '--features mock-screen'."
    );
}

#[cfg(all(feature = "terminal-buttons", feature = "mock-screen"))]
#[tokio::main]
async fn main() {
    use home_power_monitor::{
        agents::{
            Addresses,
            inputs::{
                Button,
                buttons::terminal_command_agent::{TerminalButtonConfig, TerminalCommandAgent},
            },
            screen::{
                screen_agent::{Config, ScreenAgent},
                screens::mock_screen::MockScreen,
            },
        },
        database::Database,
    };
    use home_power_monitor::{
        agents::{Payloads, inputs::power_meter_agent::PowerReading},
        postmaster,
    };
    use jsy_mk_194_rs::{
        types::{ChannelStatistics, PowerDirection},
        units::{
            ElectricCurrent, ElectricPotential, Energy, Power, ampere, kilowatt_hour, volt, watt,
        },
    };
    home_power_monitor::init_tracing();

    let mut keymap = TerminalButtonConfig::new();
    keymap.insert("a".to_string(), Button::NextScreen);
    keymap.insert("b".to_string(), Button::PreviousScreen);

    let agent = TerminalCommandAgent {
        keymap: keymap.into_iter().collect(),
        receivers: vec![Addresses::Screen],
    };
    tokio::spawn(agent.button_task());

    let screen = MockScreen::new().await;
    postmaster::register_agent!(
        Screen,
        ScreenAgent<MockScreen>,
        Config {
            screen,
            database: Database {}
        }
    )
    .unwrap();
    let mut active_power_w = 0.0_f32;
    loop {
        active_power_w = (active_power_w + 10.0) % 3000.0;
        tokio::time::sleep(std::time::Duration::from_secs(1)).await;
        postmaster::send(
            Addresses::Screen,
            Addresses::PowerMeter,
            Payloads::PowerReading(PowerReading {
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
