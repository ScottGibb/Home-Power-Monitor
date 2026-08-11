use chrono::{Datelike, Month, Utc};
use home_power_monitor::database::database_initialiser::initialise_database;
use home_power_monitor::database::{
    database_initialiser,
    database_reader::{self, DatabaseReader},
    types::YearMonth,
};
use jsy_mk_194_rs::units::kilowatt_hour;
use tracing::info;

#[tokio::main]
async fn main() {
    let config = database_initialiser::Config {
        ip_address: "127.0.0.1".to_string(),
        port: 5432,
        database_name: "db".to_string(),
        username: "admin".to_string(),
        password: "admin".to_string(),
        device_id: 1,
        device_name: "Example Meter".to_string(),
        device_location: "Example Location".to_string(),
    };
    let device_id = config.device_id.clone();
    home_power_monitor::init_tracing();
    let client = initialise_database(config)
        .await
        .expect("database init should succeed");

    let config = database_reader::Config { client, device_id };
    let reader = DatabaseReader::new(config);

    let today_naive = Utc::now().date_naive();

    loop {
        // Get all the readings
        let daily_energy = reader
            .get_daily_energy(today_naive)
            .await
            .expect("daily energy query should succeed");
        info!("Daily energy: {} kWh", daily_energy.get::<kilowatt_hour>());

        // Get Monthly energy for current month
        let current_year_month = YearMonth {
            year: today_naive.year(),
            month: Month::try_from(today_naive.month() as u8).expect("valid month from date"),
        };

        let monthly_energy = reader
            .get_monthly_energy(current_year_month)
            .await
            .expect("monthly energy query should succeed");
        info!(
            "Monthly energy: {} kWh",
            monthly_energy.get::<kilowatt_hour>()
        );

        // Get Yearly energy for current year
        let yearly_energy = reader
            .get_yearly_energy(today_naive.year())
            .await
            .expect("yearly energy query should succeed");
        info!(
            "Yearly energy: {} kWh",
            yearly_energy.get::<kilowatt_hour>()
        );
        tokio::time::sleep(std::time::Duration::from_secs(2)).await;
    }
}
