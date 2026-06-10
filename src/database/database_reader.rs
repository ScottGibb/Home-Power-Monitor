use chrono::{DateTime, Datelike, Utc};
use jsy_mk_194_rs::units::{Energy, watt_hour};
use refinery::embed_migrations;
use tokio_postgres::{Client, NoTls, connect};

embed_migrations!("./src/migrations");

pub struct DatabaseReader {
    client: Client,
    device_id: i64,
}

pub struct Config {
    pub client: Client,
    pub device_id: i64,
}

pub enum Month {
    January,
    February,
    March,
    April,
    May,
    June,
    July,
    August,
    September,
    October,
    November,
    December,
}

impl From<Month> for i32 {
    fn from(month: Month) -> Self {
        match month {
            Month::January => 1,
            Month::February => 2,
            Month::March => 3,
            Month::April => 4,
            Month::May => 5,
            Month::June => 6,
            Month::July => 7,
            Month::August => 8,
            Month::September => 9,
            Month::October => 10,
            Month::November => 11,
            Month::December => 12,
        }
    }
}
impl DatabaseReader {
    pub fn new(config: Config) -> Self {
        Self {
            client: config.client,
            device_id: config.device_id,
        }
    }
    pub fn get_daily_energy(&self, date: DateTime<Utc>) -> Energy {
        Energy::new::<watt_hour>(-1.0)
    }
    pub fn get_monthly_energy(&self, month: Month) -> Energy {
        // Placeholder for fetching monthly energy data from the database
        Energy::new::<watt_hour>(-1.0)
    }
    pub fn get_yearly_energy(&self, year: u32) -> Energy {
        // Placeholder for fetching yearly energy data from the database
        Energy::new::<watt_hour>(-1.0)
    }
}
