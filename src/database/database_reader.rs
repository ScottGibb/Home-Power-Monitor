use std::sync::Arc;

use chrono::{Datelike, NaiveDate};
use jsy_mk_194_rs::units::{Energy, watt_hour};
use refinery::embed_migrations;
use tokio_postgres::Client;

use crate::database::{
    queries::{
        DAILY_ENERGY_FOR_DATE_QUERY, HISTORICAL_MONTH_ENERGY_QUERY, HISTORICAL_YEAR_ENERGY_QUERY,
    },
    types::YearMonth,
};

pub struct DatabaseReader {
    client: Arc<Client>,
    device_id: i64,
}

pub struct Config {
    pub client: Arc<Client>,
    pub device_id: i64,
}

impl DatabaseReader {
    pub fn new(config: Config) -> Self {
        Self {
            client: config.client,
            device_id: config.device_id,
        }
    }

    pub async fn get_daily_energy(&self, date: NaiveDate) -> Result<Energy, tokio_postgres::Error> {
        // FIX 1: Pass &date directly as a native Chrono type instead of allocating a String
        let query_result = self
            .client
            .query_opt(DAILY_ENERGY_FOR_DATE_QUERY, &[&self.device_id, &date])
            .await;

        match query_result {
            Ok(Some(row)) => {
                // FIX 2: Extract as Option<f64> to match the type-safety of your other methods
                let energy_wh: f64 = row.get::<_, Option<f64>>("energy_wh").unwrap_or(0.0);
                Ok(Energy::new::<watt_hour>(energy_wh as f32))
            }
            Ok(None) => Ok(Energy::new::<watt_hour>(0.0)),
            Err(e) => Err(e),
        }
    }

    pub async fn get_monthly_energy(
        &self,
        year_month: YearMonth,
    ) -> Result<Energy, tokio_postgres::Error> {
        let month_numeric = year_month.month.number_from_month() as i32;
        let year_numeric = year_month.year;

        let row = self
            .client
            .query_one(
                HISTORICAL_MONTH_ENERGY_QUERY,
                &[&self.device_id, &month_numeric, &year_numeric],
            )
            .await?;
        let energy_wh: f64 = row.get::<_, Option<f64>>("total_energy_wh").unwrap_or(0.0);
        Ok(Energy::new::<watt_hour>(energy_wh as f32))
    }

    pub async fn get_yearly_energy(&self, year: i32) -> Result<Energy, tokio_postgres::Error> {
        let row = self
            .client
            .query_one(HISTORICAL_YEAR_ENERGY_QUERY, &[&self.device_id, &year])
            .await?;

        let energy_wh: f64 = row.get::<_, Option<f64>>("total_energy_wh").unwrap_or(0.0);
        Ok(Energy::new::<watt_hour>(energy_wh as f32))
    }
}
