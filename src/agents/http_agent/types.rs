//! HTTP response types.
//!
//! Display messages use
//! [`ScreenMessage`](crate::agents::screen::screen_message::ScreenMessage).

use serde::Serialize;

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

#[derive(Serialize)]
pub struct ErrorResponse {
    pub error: String,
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
