#![allow(unused_imports)]
#![allow(clippy::vec_init_then_push)]
commitment_issues::include_metadata!();
pub mod agents;

pub mod configs;
pub mod database;

use crate::agents::exports::mqtt_exporter_agent::MQTTExporterAgent;
use crate::agents::http_agent::routes::router;
#[cfg(feature = "http")]
use crate::agents::http_agent::{Config as HttpStateConfig, HttpState, HttpStateAgent};
#[cfg(feature = "pi-buttons")]
use crate::agents::inputs::buttons::gpio_buttons::GpioButtonHandler;
use crate::agents::inputs::database_reader_agent::{DatabaseReaderMessage, Topic};
use crate::agents::inputs::mock_power_meter_agent::MockPowerMeterAgent;
use crate::agents::inputs::power_meter_agent::PowerMeterAgent;
#[cfg(feature = "ftdi-screen")]
use crate::agents::screen::ftdi_screen_agent::{Config, FtdiMessage, FtdiScreenAgent};
#[cfg(feature = "pir")]
use crate::agents::screen::screen_watchdog::ScreenWatchDogAgent;
#[cfg(feature = "pi-screen")]
use crate::agents::screen::screens::liquid_crystal_screen::LiquidCrystalScreen;
#[cfg(feature = "mock-screen")]
use crate::agents::screen::screens::mock_screen;
#[cfg(feature = "ftdi-screen")]
use crate::agents::screen::screens::sync_ftdi_screen::FtdiScreen;
use crate::agents::screen::ui_display::UIDisplay;
#[cfg(feature = "pi-buttons")]
use crate::configs::get_gpio_button_configs;
#[cfg(feature = "pi-screen")]
use crate::configs::get_pi_screen_config;
#[cfg(feature = "pir")]
use crate::configs::get_screen_watchdog_config;
use crate::configs::{
    get_ftdi_screen_config, get_http_config, get_http_router_config, get_mqtt_exporter_config,
    get_screen_listeners,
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
    agents::exports::csv_exporter_agent::CSVExporterAgent, configs::get_csv_exporter_config,
};
use crate::{
    agents::exports::database_exporter::{self, DatabaseExporter},
    configs::get_database_config,
    database::database_initialiser::upsert_device,
};
use crate::{
    agents::inputs::database_reader_agent::DatabaseReaderAgent,
    configs::get_database_reader_agent_config,
};
use crate::{
    agents::screen::{screen_agent::ScreenAgent, screens::mock_screen::MockScreen},
    configs::get_mock_screen_agent_config,
};
use crate::{
    agents::{
        Addresses,
        calculators::average_agent::{self, AverageAgent},
        debug_agent::DebugAgent,
        inputs::buttons::terminal_command_agent::TerminalCommandHandler,
    },
    configs::get_average_agent_config,
};

use crate::agents::{Payloads, postmaster};
#[cfg(feature = "pi-screen")]
use liquid_crystal::LiquidCrystal;
use post_haste::init_postmaster;
#[cfg(feature = "pi-screen")]
use rpi_pal::gpio::OutputPin;
use std::sync::Arc;
use std::sync::mpsc::Sender;
use std::time::Duration;
use std::vec;
use tokio::sync::mpsc;
use tracing::{error, info, warn};
use tracing_subscriber::EnvFilter;

const QUEUE_SIZE: usize = 15;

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

pub async fn setup_agents() {
    let power_meter_config = get_power_meter_config();
    #[cfg(feature = "database")]
    let id = power_meter_config.id;
    match postmaster::register_agent!(DebugAgent, DebugAgent, (), QUEUE_SIZE) {
        Ok(_) => info!("Registered DebugAgent"),
        Err(e) => error!(error = ?e, "Failed to register DebugAgent"),
    }
    setup_math_agents().await;
    #[cfg(feature = "csv")]
    match postmaster::register_agent!(CSV, CSVExporterAgent, get_csv_exporter_config(), QUEUE_SIZE)
    {
        Ok(_) => info!("Registered CSVExporterAgent"),
        Err(e) => error!(error = ?e, "Failed to register CSVExporterAgent"),
    }
    #[cfg(feature = "mqtt")]
    match postmaster::register_agent!(
        MQTT,
        MQTTExporterAgent,
        get_mqtt_exporter_config(),
        QUEUE_SIZE
    ) {
        Ok(_) => info!("Registered MQTTExporterAgent"),
        Err(e) => error!(error = ?e, "Failed to register MQTTExporterAgent"),
    }
    #[cfg(feature = "database")]
    setup_database_agents(id).await;

    #[cfg(feature = "pi-screen")]
    match postmaster::register_agent!(
        PiScreen,
        ScreenAgent<
            LiquidCrystalScreen<OutputPin>,
            { liquid_crystal_screen::SCREEN_WIDTH as usize },
            { liquid_crystal_screen::SCREEN_HEIGHT },
        >,
        get_pi_screen_config().await.unwrap(),
        QUEUE_SIZE
    ) {
        Ok(_) => info!("Registered PiScreen agent"),
        Err(e) => error!(error = ?e, "Failed to register PiScreen agent"),
    }

    #[cfg(not(feature = "mock-power-meter"))]
    match postmaster::register_agent!(PowerMeter, PowerMeterAgent, power_meter_config, QUEUE_SIZE) {
        Ok(_) => info!("Registered PowerMeterAgent"),
        Err(e) => error!(error = ?e, "Failed to register PowerMeterAgent"),
    }
    #[cfg(feature = "mock-power-meter")]
    match postmaster::register_agent!(
        PowerMeter,
        MockPowerMeterAgent,
        power_meter_config,
        QUEUE_SIZE
    ) {
        Ok(_) => info!("Registered MockPowerMeterAgent"),
        Err(e) => error!(error = ?e, "Failed to register MockPowerMeterAgent"),
    }

    #[cfg(feature = "mock-screen")]
    match postmaster::register_agent!(
        MockScreen,
        ScreenAgent<
            MockScreen,
            { mock_screen::SCREEN_WIDTH },
            { mock_screen::SCREEN_HEIGHT },
        >,
        get_mock_screen_agent_config().await,
        QUEUE_SIZE
    ) {
        Ok(_) => info!("Registered MockScreen agent"),
        Err(e) => error!(error = ?e, "Failed to register MockScreen agent"),
    }
    #[cfg(feature = "pir")]
    match postmaster::register_agent!(
        ScreenWatchDog,
        ScreenWatchDogAgent,
        get_screen_watchdog_config(),
        QUEUE_SIZE
    ) {
        Ok(_) => info!("Registered ScreenWatchDog agent"),
        Err(e) => error!(error = ?e, "Failed to register ScreenWatchDog agent"),
    }

    info!("Finished setup_agents");
}

pub async fn setup_math_agents() {
    match postmaster::register_agent!(
        AverageAgent,
        AverageAgent,
        get_average_agent_config(),
        QUEUE_SIZE
    ) {
        Ok(_) => info!("Registered AverageAgent"),
        Err(e) => error!(error = ?e, "Failed to register AverageAgent"),
    }
    match postmaster::register_agent!(
        Accumalator,
        AccumalatorAgent,
        get_accumalator_agent_config(),
        QUEUE_SIZE
    ) {
        Ok(_) => info!("Registered AccumalatorAgent"),
        Err(e) => error!(error = ?e, "Failed to register AccumalatorAgent"),
    }
    match postmaster::register_agent!(CostAgent, CostAgent, get_cost_agent_config(), QUEUE_SIZE) {
        Ok(_) => info!("Registered CostAgent"),
        Err(e) => error!(error = ?e, "Failed to register CostAgent"),
    }
}

pub async fn setup_database_agents(id: i64) {
    let client = Arc::new(
        initialise_database(get_database_config())
            .await
            .expect("Failed to initialise database"),
    );
    upsert_device(&client, 1, "Main".to_string()).await.unwrap();

    match postmaster::register_agent!(
        Database,
        DatabaseExporter,
        database_exporter::Config {
            client: Arc::clone(&client)
        },
        QUEUE_SIZE
    ) {
        Ok(_) => info!("Registered DatabaseExporter"),
        Err(e) => error!(error = ?e, "Failed to register DatabaseExporter"),
    }

    match postmaster::register_agent!(
        DatabaseReader,
        DatabaseReaderAgent,
        get_database_reader_agent_config(id, Arc::clone(&client)),
        QUEUE_SIZE
    ) {
        Ok(_) => info!("Registered DatabaseReaderAgent"),
        Err(e) => error!(error = ?e, "Failed to register DatabaseReaderAgent"),
    }
    #[cfg(feature = "mock-screen")]
    setup_screen_refresh_rate(Addresses::MockScreen).await;
    #[cfg(feature = "ftdi-screen")]
    setup_screen_refresh_rate(Addresses::FtdiScreen).await;
    #[cfg(feature = "pi-screen")]
    setup_screen_refresh_rate(Addresses::PiScreen).await;
}

pub async fn setup_screen_refresh_rate(address: Addresses) {
    postmaster::send(
        Addresses::DatabaseReader,
        Addresses::Core,
        Payloads::DatabaseReader(DatabaseReaderMessage::Subscribe {
            address,
            period: Duration::from_mins(30),
            reading: Topic::Monthly,
        }),
    )
    .await
    .unwrap();
    postmaster::send(
        Addresses::DatabaseReader,
        Addresses::Core,
        Payloads::DatabaseReader(DatabaseReaderMessage::Subscribe {
            address,
            period: Duration::from_hours(8),
            reading: Topic::Yearly,
        }),
    )
    .await
    .unwrap();
}
pub async fn setup_terminal_buttons() {
    let keymap = get_terminal_button_configs();
    let receivers = vec![
        #[cfg(feature = "mock-screen")]
        Addresses::MockScreen,
        #[cfg(feature = "ftdi-screen")]
        Addresses::FtdiScreen,
        #[cfg(feature = "pi-screen")]
        Addresses::PiScreen,
        #[cfg(feature = "pir")]
        Addresses::ScreenWatchDog,
    ];
    let agent = TerminalCommandHandler { keymap, receivers };
    tokio::spawn(agent.button_task());
    info!("Registered TerminalCommand Handler");
}

#[cfg(feature = "pi-buttons")]
pub async fn setup_gpio_buttons() -> GpioButtonHandler {
    let configs = get_gpio_button_configs();
    let handler = GpioButtonHandler::new(configs);
    info!("Registered GPIO button handler");
    handler
}
#[cfg(feature = "ftdi-screen")]
pub async fn setup_ftdi_screen_agent() {
    let (screen_tx, mut screen_rx): (mpsc::Sender<FtdiMessage>, mpsc::Receiver<FtdiMessage>) =
        mpsc::channel(100);

    tokio::task::spawn_blocking(move || {
        tokio::runtime::Handle::current().block_on(async {
            let mut ftdi_screen = FtdiScreen::new(get_ftdi_screen_config()).await;
            while let Some(message) = screen_rx.recv().await {
                match message {
                    FtdiMessage::UpdateDisplay(screen_data) => {
                        ftdi_screen.update_display(screen_data).await;
                    }
                    FtdiMessage::SetBacklightState(state) => {
                        match ftdi_screen.set_backlight_state(state) {
                            Ok(_) => {}
                            Err(e) => {
                                warn!(error = ?e, "Failed to set backlight state");
                            }
                        }
                    }
                }
            }
        });
    });
    match postmaster::register_agent!(
        FtdiScreen,
        FtdiScreenAgent,
        Config {
            screen_tx,
            listeners: get_screen_listeners(),
        },
        QUEUE_SIZE
    ) {
        Ok(_) => info!("Registered FtdiScreenAgent"),
        Err(e) => error!(error = ?e, "Failed to register FtdiScreenAgent"),
    }
}

#[cfg(feature = "http")]
pub async fn setup_http_endpoint() -> HttpState {
    let config = get_http_config();
    let state = HttpState::default();
    match postmaster::register_agent!(
        HttpAgent,
        HttpStateAgent,
        HttpStateConfig {
            state: state.clone()
        },
        QUEUE_SIZE
    ) {
        Ok(_) => info!("Registered HttpStateAgent"),
        Err(e) => error!(error = ?e, "Failed to register HttpStateAgent"),
    }

    let app = router(state.clone(), get_http_router_config());
    let address = std::net::SocketAddr::new(config.bind_address, config.port);
    let listener = match tokio::net::TcpListener::bind(address).await {
        Ok(listener) => listener,
        Err(e) => {
            error!(%address, error = ?e, "Failed to bind HTTP server");
            panic!("Failed to bind HTTP server to {address}: {e}");
        }
    };

    tokio::spawn(async move {
        info!(%address, "HTTP server listening");
        if let Err(e) = axum::serve(listener, app).await {
            error!(error = ?e, "HTTP server stopped unexpectedly");
        }
    });

    state
}
