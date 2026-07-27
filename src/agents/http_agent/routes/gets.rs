use axum::{extract::State, http::StatusCode, response::Json};
use jsy_mk_194_rs::units::{kilowatt_hour, watt};
use tracing::warn;

use crate::agents::screen::screen_message::ScreenMessage;
use crate::metadata;

use super::{
    super::types::{CostResponse, EnergyResponse, PowerResponse, VersionResponse},
    HttpState,
};

pub(super) async fn instant_power(
    State(state): State<HttpState>,
) -> Result<Json<PowerResponse>, StatusCode> {
    let snapshot = state.snapshot().await;
    let reading = snapshot.instant_power.ok_or_else(|| {
        warn!("Instant power requested before a reading is available");
        StatusCode::SERVICE_UNAVAILABLE
    })?;

    Ok(Json(PowerResponse {
        watts: reading.reading.active_power.get::<watt>(),
    }))
}

pub(super) async fn average_power(
    State(state): State<HttpState>,
) -> Result<Json<PowerResponse>, StatusCode> {
    let snapshot = state.snapshot().await;
    let power = snapshot.average_power.ok_or_else(|| {
        warn!("Average power requested before a reading is available");
        StatusCode::SERVICE_UNAVAILABLE
    })?;

    Ok(Json(PowerResponse {
        watts: power.get::<watt>(),
    }))
}

pub(super) async fn energy_today(
    State(state): State<HttpState>,
) -> Result<Json<EnergyResponse>, StatusCode> {
    let snapshot = state.snapshot().await;
    let energy = snapshot.energy_today.ok_or_else(|| {
        warn!("Today's energy requested before an energy update is available");
        StatusCode::SERVICE_UNAVAILABLE
    })?;

    Ok(Json(EnergyResponse {
        kwh: energy.energy.get::<kilowatt_hour>(),
    }))
}

pub(super) async fn energy_lifetime(
    State(state): State<HttpState>,
) -> Result<Json<EnergyResponse>, StatusCode> {
    let snapshot = state.snapshot().await;
    let energy = snapshot.energy_today.ok_or_else(|| {
        warn!("Lifetime energy requested before an energy update is available");
        StatusCode::SERVICE_UNAVAILABLE
    })?;

    Ok(Json(EnergyResponse {
        kwh: energy.lifetime_energy.get::<kilowatt_hour>(),
    }))
}

pub(super) async fn cost_today(
    State(state): State<HttpState>,
) -> Result<Json<CostResponse>, StatusCode> {
    let snapshot = state.snapshot().await;
    let cost = snapshot.cost_today.ok_or_else(|| {
        warn!("Today's cost requested before a cost update is available");
        StatusCode::SERVICE_UNAVAILABLE
    })?;

    Ok(Json(CostResponse {
        gbp: format!("{:.2}", cost.round_dp(2)),
    }))
}

pub(super) async fn display_status(
    State(state): State<HttpState>,
) -> Result<Json<ScreenMessage>, StatusCode> {
    let snapshot = state.snapshot().await;
    let display = snapshot.display.ok_or_else(|| {
        warn!("Display requested before a display message is available");
        StatusCode::SERVICE_UNAVAILABLE
    })?;

    Ok(Json(display))
}

pub(super) async fn version() -> Json<VersionResponse> {
    Json(VersionResponse {
        schema_version: metadata::schema(),
        compile_time: metadata::compile_time(),
        commit_hash: metadata::short_hash(),
        is_dirty_build: metadata::is_dirty(),
        tag_description: metadata::tag_describe(),
        last_author: metadata::last_author(),
    })
}
