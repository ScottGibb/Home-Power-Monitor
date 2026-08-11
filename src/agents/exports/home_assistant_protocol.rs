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
