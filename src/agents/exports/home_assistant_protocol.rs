pub struct HomeAssistantSensorDiscovery {
    pub name: String,
    pub unique_id: String,
    pub state_topic: String,
    pub unit_of_measurement: String,
    pub device_class: String,
    pub state_class: String,
    pub device_identifier: String,
    pub device_name: String,
    pub manufacturer: String,
}

pub struct HomeAssistantEnergyDiscovery {
    sensor: HomeAssistantSensorDiscovery,
}

impl Default for HomeAssistantEnergyDiscovery {
    fn default() -> Self {
        Self {
            sensor: HomeAssistantSensorDiscovery {
                name: "Home Power Energy".to_string(),
                unique_id: "home_power_monitor_energy".to_string(),
                state_topic: "home_power_monitor/energy/total_kwh".to_string(),
                unit_of_measurement: "kWh".to_string(),
                device_class: "energy".to_string(),
                state_class: "total_increasing".to_string(),
                device_identifier: "home_power_monitor".to_string(),
                device_name: "Home Power Monitor".to_string(),
                manufacturer: "home_power_monitor".to_string(),
            },
        }
    }
}

impl HomeAssistantEnergyDiscovery {
    #[must_use]
    pub fn discovery_topic(&self) -> String {
        format!("homeassistant/sensor/{}/config", self.sensor.unique_id)
    }

    #[must_use]
    pub fn state_topic(&self) -> &str {
        &self.sensor.state_topic
    }

    #[must_use]
    pub fn to_json_string(&self) -> String {
        self.sensor.to_json_string()
    }
}

/// Home Assistant occupancy entity driven by the existing PIR/backlight messages.
pub struct HomeAssistantPresenceDiscovery {
    name: String,
    unique_id: String,
    location: String,
}

impl Default for HomeAssistantPresenceDiscovery {
    fn default() -> Self {
        Self {
            name: "Hallway Cupboard".to_string(),
            unique_id: "home_power_monitor_presence".to_string(),
            location: "Hallway".to_string(),
        }
    }
}

impl HomeAssistantPresenceDiscovery {
    #[must_use]
    pub fn discovery_topic(&self) -> String {
        format!("homeassistant/binary_sensor/{}/config", self.unique_id)
    }

    #[must_use]
    pub fn state_topic(&self) -> String {
        format!("home_power_monitor/presence/{}/state", self.unique_id)
    }

    #[must_use]
    pub fn to_json_string(&self) -> String {
        let device = serde_json::json!({
            "identifiers": ["home_power_monitor"],
            "name": "Home Power Monitor",
            "manufacturer": "home_power_monitor",
            "suggested_area": &self.location,
        });
        serde_json::json!({
            "name": &self.name,
            "unique_id": &self.unique_id,
            "state_topic": self.state_topic(),
            "device_class": "occupancy",
            "payload_on": "ON",
            "payload_off": "OFF",
            "device": device,
        })
        .to_string()
    }
}

impl HomeAssistantSensorDiscovery {
    #[must_use]
    pub fn to_json_string(&self) -> String {
        format!(
            "{{\"name\":\"{}\",\"unique_id\":\"{}\",\"state_topic\":\"{}\",\"unit_of_measurement\":\"{}\",\"device_class\":\"{}\",\"state_class\":\"{}\",\"device\":{{\"identifiers\":[\"{}\"],\"name\":\"{}\",\"manufacturer\":\"{}\"}}}}",
            self.name,
            self.unique_id,
            self.state_topic,
            self.unit_of_measurement,
            self.device_class,
            self.state_class,
            self.device_identifier,
            self.device_name,
            self.manufacturer,
        )
    }
}
