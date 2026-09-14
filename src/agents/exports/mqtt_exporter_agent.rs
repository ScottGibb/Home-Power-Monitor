use super::home_assistant_protocol::HomeAssistantPresenceDiscovery;
use crate::agents::inputs::buttons::Button;
use crate::{
    agents::{
        Addresses, Payloads,
        calculators::accumalator_agent::AccumulatedEnergyUpdate,
        exports::home_assistant_protocol::{
            HomeAssistantEnergyDiscovery, HomeAssistantSensorDiscovery,
        },
        inputs::power_meter_agent::PowerReading,
    },
    postmaster::{self, Message},
};
use jsy_mk_194_rs::units::{kilowatt_hour, watt};
use post_haste::agent::{Agent, Inbox};
use rumqttc::{AsyncClient, MqttOptions, QoS};
use tracing::{error, info, trace, warn};

const DISCOVERY_TOPIC: &str = "homeassistant/sensor/home_power_monitor_active_power/config";
const STATE_TOPIC: &str = "home_power_monitor/power/active_w";

pub struct MQTTExporterAgent {
    _address: Addresses,
    client: AsyncClient,
    energy: HomeAssistantEnergyDiscovery,
    presence: HomeAssistantPresenceDiscovery,
}

#[derive(serde::Deserialize)]
pub struct Config {
    #[serde(rename = "mqtt_server_address")]
    pub server_address: String,
    #[serde(rename = "mqtt_server_port")]
    pub port: u16,
}

impl Agent for MQTTExporterAgent {
    type Address = Addresses;
    type Message = Message;
    type Config = Config;

    async fn create(address: Self::Address, config: Self::Config) -> Self {
        let (client, mut eventloop) = Self::create_client(&config);

        // Spawn event loop to handle connection in background
        tokio::spawn(async move {
            loop {
                match eventloop.poll().await {
                    Ok(_) => {}
                    Err(e) => {
                        error!(error = ?e, "MQTT connection error");
                        tokio::time::sleep(tokio::time::Duration::from_secs(1)).await;
                    }
                }
            }
        });

        let agent = Self {
            _address: address,
            client,
            energy: HomeAssistantEnergyDiscovery::default(),
            presence: HomeAssistantPresenceDiscovery::default(),
        };

        match agent.publish_discovery().await {
            Ok(()) => {
                trace!("Published Home Assistant MQTT discovery config");
            }
            Err(err) => {
                error!(error = ?err, "Failed to publish Home Assistant MQTT discovery");
            }
        }

        agent
    }

    async fn run(self, mut inbox: Inbox<Self::Message>) -> ! {
        loop {
            let received_message = inbox
                .recv()
                .await
                .expect("MQTTExporterAgent inbox closed; agent can no longer receive updates");
            match &received_message.payload {
                Payloads::PowerReading(reading) => {
                    if let Err(err) = self.publish_power_state(reading).await {
                        error!(error = ?err, "Failed to publish power state to MQTT");
                    }
                }
                Payloads::AccumalatedEnergyUpdate(update) => {
                    if let Err(err) = self.publish_energy_state(update).await {
                        error!(error = ?err, "Failed to publish energy state to MQTT");
                    }
                }
                Payloads::ButtonPressed(button) => {
                    if let Err(err) = self.publish_presence_state(*button).await {
                        error!(error = ?err, "Failed to publish presence state to MQTT");
                    }
                }
                _ => {
                    warn!(payload = ?received_message.payload, "MQTTExporterAgent received unexpected message");
                }
            }
        }
    }
}

impl MQTTExporterAgent {
    fn create_client(config: &Config) -> (AsyncClient, rumqttc::EventLoop) {
        let mut mqttoptions =
            MqttOptions::new("home_power_monitor", &config.server_address, config.port);
        mqttoptions.set_keep_alive(std::time::Duration::from_mins(1));
        mqttoptions.set_clean_session(true);

        AsyncClient::new(mqttoptions, 10)
    }

    async fn publish_discovery(&self) -> Result<(), rumqttc::ClientError> {
        let power_payload = HomeAssistantSensorDiscovery {
            name: "Home Power Active Power".to_string(),
            unique_id: "home_power_monitor".to_string(),
            state_topic: STATE_TOPIC.to_string(),
            unit_of_measurement: "W".to_string(),
            device_class: "power".to_string(),
            state_class: "measurement".to_string(),
            device_identifier: "home_power_monitor".to_string(),
            device_name: "Home Power Monitor".to_string(),
            manufacturer: "home_power_monitor".to_string(),
        }
        .to_json_string();
        self.publish(DISCOVERY_TOPIC, &power_payload, true).await?;
        trace!(topic = DISCOVERY_TOPIC, "Published MQTT discovery message");

        self.publish(
            &self.energy.discovery_topic(),
            &self.energy.to_json_string(),
            true,
        )
        .await?;
        trace!(
            topic = %self.energy.discovery_topic(),
            "Published MQTT energy discovery message"
        );
        self.publish(
            &self.presence.discovery_topic(),
            &self.presence.to_json_string(),
            true,
        )
        .await?;
        Ok(())
    }

    async fn publish_power_state(
        &self,
        reading: &PowerReading,
    ) -> Result<(), rumqttc::ClientError> {
        let payload = reading.reading.active_power.get::<watt>().to_string();
        self.publish(STATE_TOPIC, &payload, false).await?;
        trace!(topic = STATE_TOPIC, payload = %payload, "Published MQTT power state");
        Ok(())
    }

    async fn publish_energy_state(
        &self,
        update: &AccumulatedEnergyUpdate,
    ) -> Result<(), rumqttc::ClientError> {
        let payload = update.lifetime_energy.get::<kilowatt_hour>().to_string();
        self.publish(self.energy.state_topic(), &payload, false)
            .await?;
        trace!(topic = self.energy.state_topic(), payload = %payload, "Published MQTT energy state");
        Ok(())
    }

    async fn publish_presence_state(&self, button: Button) -> Result<(), rumqttc::ClientError> {
        let payload = match button {
            Button::TurnOnBacklight => "ON",
            Button::TurnOffBacklight => "OFF",
            _ => return Ok(()),
        };
        self.publish(&self.presence.state_topic(), payload, true)
            .await
    }

    async fn publish(
        &self,
        topic: &str,
        payload: &str,
        retain: bool,
    ) -> Result<(), rumqttc::ClientError> {
        self.client
            .publish(topic, QoS::AtMostOnce, retain, payload.as_bytes())
            .await
    }
}
