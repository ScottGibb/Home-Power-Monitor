use serde::{Deserialize, Serialize};

#[derive(Serialize)]
pub struct PowerResponse {
    pub watts: f32,
}

#[derive(Serialize)]
pub struct EnergyResponse {
    pub kwh: f32,
}

#[derive(Serialize)]
pub struct CostResponse {
    pub gbp: String,
}

#[derive(Deserialize, Serialize)]
#[serde(tag = "type", rename_all = "kebab-case")]
pub enum DisplayRequest {
    Custom { title: String, content: String },
    Error { message: String },
}

#[derive(Serialize)]
pub struct VersionResponse {
    pub schema_version: u8,
    pub compile_time: &'static str,
    pub commit_hash: &'static str,
    pub is_dirty_build: bool,
    pub tag_description: &'static str,
    pub last_author: &'static str,
}
