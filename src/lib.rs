#![allow(unused_imports)]
#![feature(variant_count)]

commitment_issues::include_metadata!();
pub mod agents;
pub mod configs;
pub mod database;

#[cfg(feature = "mqtt")]
use crate::agents::exports::mqtt_exporter_agent::MQTTExporterAgent;
#[cfg(not(feature = "mock-power-meter"))]
use crate::agents::inputs::power_meter_agent::PowerMeterAgent;
#[cfg(any(feature = "mock-screen", feature = "ftdi-screen"))]
use crate::{
    agents::inputs::database_reader_agent::DatabaseReaderAgent,
    configs::get_database_reader_agent_config,
};

#[cfg(feature = "mock-power-meter")]
use crate::agents::inputs::mock_power_meter_agent::MockPowerMeterAgent;

#[cfg(feature = "mqtt")]
use crate::configs::get_mqtt_exporter_config;
#[cfg(feature = "database")]
use crate::{
    agents::exports::database_exporter::{self, DatabaseExporter},
    configs::get_database_config,
    database::database_initialiser::upsert_device,
};
#[cfg(feature = "ftdi-screen")]
use crate::{
    agents::screen::{
        ftdi_screen_agent::{Config, FtdiScreenAgent, SCREEN_HEIGHT, SCREEN_WIDTH},
        screens::sync_ftdi_screen::FtdiScreen,
    },
    database::database_reader::DatabaseReader,
};

#[cfg(feature = "csv")]
use crate::{
    agents::exports::csv_exporter_agent::CSVExporterAgent, configs::get_csv_exporter_config,
};
#[cfg(feature = "mock-screen")]
use crate::{
    agents::screen::{screen_agent::ScreenAgent, screens::mock_screen::MockScreen},
    configs::get_screen_agent_config,
};

use crate::{
    agents::calculators::{
        accumalator_agent::{AccumalatorAgent, AccumulatedEnergyUpdate},
        cost_agent::CostAgent,
    },
    configs::{
        get_accumalator_agent_config, get_cost_agent_config, get_power_meter_config,
        get_terminal_button_configs,
    },
    database::database_initialiser::initialise_database,
};
use crate::{
    agents::{
        Addresses,
        calculators::average_agent::{self, AverageAgent},
        debug_agent::DebugAgent,
        inputs::buttons::terminal_command_agent::TerminalCommandAgent,
    },
    configs::get_average_agent_config,
};

use post_haste::init_postmaster;
#[cfg(feature = "ftdi-screen")]
use tokio::sync::mpsc;
use tracing::info;
use tracing_subscriber::EnvFilter;

use crate::agents::Payloads;

init_postmaster!(Addresses, Payloads);

pub fn init_tracing() {
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    let _ = tracing_subscriber::fmt().with_env_filter(filter).try_init();
}

pub fn print_metadata() {
    info!("Here is the binary metadata");
    info!(schema_version = %metadata::schema(), "metadata");
    info!(compile_time = %metadata::compile_time(), "metadata");
    info!(commit_hash = %metadata::short_hash(), "metadata");
    info!(is_dirty_build = %metadata::is_dirty(), "metadata");
    info!(tag_description = %metadata::tag_describe(), "metadata");
    info!(last_author = %metadata::last_author(), "metadata");
}

#[cfg(feature = "database")]
use std::sync::Arc;
use std::sync::mpsc::Sender;

pub async fn setup_agents() {
    let power_meter_config = get_power_meter_config();
    let id = power_meter_config.id;
    postmaster::register_agent!(DebugAgent, DebugAgent, ()).unwrap();
    setup_math_agents().await;
    #[cfg(feature = "csv")]
    postmaster::register_agent!(CSV, CSVExporterAgent, get_csv_exporter_config()).unwrap();
    #[cfg(feature = "mqtt")]
    postmaster::register_agent!(MQTT, MQTTExporterAgent, get_mqtt_exporter_config()).unwrap();
    #[cfg(feature = "database")]
    setup_database_agents(id).await;
    #[cfg(feature = "mock-screen")]
    postmaster::register_agent!(
        Screen,
        ScreenAgent<MockScreen>,
        get_screen_agent_config().await
    )
    .unwrap();

    #[cfg(not(feature = "mock-power-meter"))]
    postmaster::register_agent!(PowerMeter, PowerMeterAgent, power_meter_config).unwrap();
    #[cfg(feature = "mock-power-meter")]
    postmaster::register_agent!(PowerMeter, MockPowerMeterAgent, power_meter_config).unwrap();
}

pub async fn setup_math_agents() {
    postmaster::register_agent!(AverageAgent, AverageAgent, get_average_agent_config()).unwrap();
    postmaster::register_agent!(
        Accumalator,
        AccumalatorAgent,
        get_accumalator_agent_config()
    )
    .unwrap();
    postmaster::register_agent!(CostAgent, CostAgent, get_cost_agent_config()).unwrap();
}

#[cfg(feature = "database")]
pub async fn setup_database_agents(id: i64) {
    #[cfg(any(feature = "mock-screen", feature = "ftdi-screen"))]
    use crate::agents::inputs::database_reader_agent::{DatabaseReaderMessage, Topic};

    let client = Arc::new(initialise_database(get_database_config()).await.unwrap());
    upsert_device(&client, 1, "Main".to_string()).await.unwrap();

    postmaster::register_agent!(
        Database,
        DatabaseExporter,
        database_exporter::Config {
            client: Arc::clone(&client)
        }
    )
    .unwrap();

    #[cfg(any(feature = "mock-screen", feature = "ftdi-screen"))]
    postmaster::register_agent!(
        DatabaseReader,
        DatabaseReaderAgent,
        get_database_reader_agent_config(id, Arc::clone(&client))
    )
    .unwrap();

    #[cfg(any(feature = "mock-screen", feature = "ftdi-screen"))]
    postmaster::send(
        Addresses::DatabaseReader,
        Addresses::Core,
        Payloads::DatabaseReader(DatabaseReaderMessage::Subscribe {
            address: Addresses::Screen,
            period: std::time::Duration::from_mins(30),
            reading: Topic::Monthly,
        }),
    )
    .await
    .unwrap();
    #[cfg(any(feature = "mock-screen", feature = "ftdi-screen"))]
    postmaster::send(
        Addresses::DatabaseReader,
        Addresses::Core,
        Payloads::DatabaseReader(DatabaseReaderMessage::Subscribe {
            address: Addresses::Screen,
            period: std::time::Duration::from_hours(8),
            reading: Topic::Yearly,
        }),
    )
    .await
    .unwrap();
}

#[cfg(feature = "terminal-buttons")]
pub async fn setup_terminal_buttons() {
    let keymap = get_terminal_button_configs();
    let agent = TerminalCommandAgent {
        keymap,
        receivers: vec![Addresses::Screen],
    };
    tokio::spawn(agent.button_task());
}

#[cfg(feature = "gpio-buttons")]
pub async fn setup_gpio_buttons() {
    unimplemented!("GPIO button support is not yet implemented");
}

#[cfg(feature = "ftdi-screen")]
pub async fn setup_ftdi_screen_agent() {
    let (screen_tx, screen_rx) = mpsc::channel(100);

    tokio::task::spawn_blocking(move || {
        let mut ftdi_screen = FtdiScreen::new();
        let mut screen_rx = screen_rx;
        tokio::runtime::Handle::current().block_on(async {
            while let Some(screen_buff) = screen_rx.recv().await {
                ftdi_screen.update_display(screen_buff);
            }
        });
    });
    postmaster::register_agent!(Screen, FtdiScreenAgent, Config { screen_tx }).unwrap();
}
