use jsy_mk_194_rs::units::{Energy, watt_hour};
use refinery::embed_migrations;
use tokio_postgres::{Client, NoTls, connect};

embed_migrations!("./src/migrations");

pub struct DatabaseReader {
    client: Client,
}

impl DatabaseReader {
    pub fn new(database: Client) -> Self {
        Self { client: database }
    }
    pub fn get_daily_energy(&self) -> Energy {
        // Placeholder for fetching daily energy data from the database
        Energy::new::<watt_hour>(-1.0)
    }
    pub fn get_monthly_energy(&self) -> Energy {
        // Placeholder for fetching monthly energy data from the database
        Energy::new::<watt_hour>(-1.0)
    }
    pub fn get_yearly_energy(&self) -> Energy {
        // Placeholder for fetching yearly energy data from the database
        Energy::new::<watt_hour>(-1.0)
    }
}
