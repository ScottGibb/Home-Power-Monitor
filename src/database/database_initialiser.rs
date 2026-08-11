use sqlx::{
    PgPool,
    postgres::{PgConnectOptions, PgPoolOptions},
};
use std::{error::Error, sync::Arc};

#[derive(serde::Deserialize)]
pub struct Config {
    #[serde(rename = "database_ip_address")]
    pub ip_address: String,
    #[serde(rename = "database_port")]
    pub port: u16,
    #[serde(rename = "database_name")]
    pub database_name: String,
    #[serde(rename = "database_username")]
    pub username: String,
    #[serde(rename = "database_password")]
    pub password: String,
    #[serde(rename = "power_meter_id")] // This is the same ID as the Power Meter ID
    pub device_id: i64,
    pub device_name: String,
    pub device_location: String,
}

pub type DataBaseClient = PgPool;

pub async fn initialise_database(config: Config) -> Result<DataBaseClient, Box<dyn Error>> {
    let connect_options = PgConnectOptions::new()
        .host(&config.ip_address)
        .port(config.port)
        .database(&config.database_name)
        .username(&config.username)
        .password(&config.password);

    // Create a connection pool (defaults to max 10 connections)
    let pool = PgPoolOptions::new().connect_with(connect_options).await?;

    // Run embedded migrations from ./src/migrations
    sqlx::migrate!("./src/migrations").run(&pool).await?;
    // Insert Device into Database
    upsert_device(
        &pool,
        config.device_id,
        config.device_name.as_str(),
        config.device_location.as_str(),
    )
    .await?;

    Ok(pool)
}

pub async fn upsert_device(
    client: &DataBaseClient,
    id: i64,
    name: &str,
    location: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query_file!("src/queries/upsert_device_by_id.sql", id, name, location)
        .execute(client)
        .await?;

    Ok(())
}
