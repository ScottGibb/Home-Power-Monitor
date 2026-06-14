use std::error::Error;

use refinery::embed_migrations;
use tokio_postgres::{Client, NoTls, connect};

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
}

embed_migrations!("./src/migrations");
pub async fn initialise_database(config: Config) -> Result<Client, Box<dyn Error>> {
    let connection_string = format!(
        "host={} port={} dbname={} user={} password={}",
        config.ip_address, config.port, config.database_name, config.username, config.password
    );

    let (mut client, connection) = connect(&connection_string, NoTls).await?;
    // Spawn the connection to run in the background
    tokio::spawn(async move {
        if let Err(e) = connection.await {
            eprintln!("Database connection error: {}", e);
        }
    });
    // Run database migrations here using refinery
    migrations::runner().run_async(&mut client).await?;

    Ok(client)
}
pub async fn upsert_device(
    client: &Client,
    device_id: i64,
    device_location: String,
) -> Result<(), Box<dyn Error>> {
    client
        .execute(
            "INSERT INTO devices (id, location) VALUES ($1, $2)
             ON CONFLICT (id) DO UPDATE SET location = EXCLUDED.location",
            &[&device_id, &device_location],
        )
        .await?;
    Ok(())
}
