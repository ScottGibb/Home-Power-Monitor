use axum::{
    Extension, Router,
    extract::{Path, State},
    http::StatusCode,
    response::Json,
    routing::{get, post},
};
use jsy_mk_194_rs::units::{kilowatt_hour, watt};
use tracing::warn;

use crate::{
    agents::{Addresses, Payloads, inputs::buttons::Button},
    metadata, postmaster,
};

use super::{
    HttpState,
    types::{CostResponse, EnergyResponse, PowerResponse, VersionResponse},
};

pub struct RouterConfig {
    pub button_receivers: Vec<Addresses>,
}

pub fn router(state: HttpState, config: RouterConfig) -> Router {
    Router::new()
        .route("/api/v1/power/instant", get(instant_power))
        .route("/api/v1/power/average", get(average_power))
        .route("/api/v1/energy/today", get(energy_today))
        .route("/api/v1/energy/lifetime", get(energy_lifetime))
        .route("/api/v1/cost/today", get(cost_today))
        .route("/api/v1/display", get(display_status))
        .route("/api/v1/buttons/{button}", post(press_button))
        .route("/version", get(version))
        .layer(Extension(config.button_receivers))
        .with_state(state)
}

async fn instant_power(State(state): State<HttpState>) -> Result<Json<PowerResponse>, StatusCode> {
    let snapshot = state.snapshot().await;
    let reading = snapshot.instant_power.ok_or_else(|| {
        warn!("Instant power requested before a reading is available");
        StatusCode::SERVICE_UNAVAILABLE
    })?;

    Ok(Json(PowerResponse {
        watts: reading.reading.active_power.get::<watt>(),
    }))
}

async fn average_power(State(state): State<HttpState>) -> Result<Json<PowerResponse>, StatusCode> {
    let snapshot = state.snapshot().await;
    let power = snapshot.average_power.ok_or_else(|| {
        warn!("Average power requested before a reading is available");
        StatusCode::SERVICE_UNAVAILABLE
    })?;

    Ok(Json(PowerResponse {
        watts: power.get::<watt>(),
    }))
}

async fn energy_today(State(state): State<HttpState>) -> Result<Json<EnergyResponse>, StatusCode> {
    let snapshot = state.snapshot().await;
    let energy = snapshot.energy_today.ok_or_else(|| {
        warn!("Today's energy requested before an energy update is available");
        StatusCode::SERVICE_UNAVAILABLE
    })?;

    Ok(Json(EnergyResponse {
        kwh: energy.energy.get::<kilowatt_hour>(),
    }))
}

async fn energy_lifetime(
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

async fn cost_today(State(state): State<HttpState>) -> Result<Json<CostResponse>, StatusCode> {
    let snapshot = state.snapshot().await;
    let cost = snapshot.cost_today.ok_or_else(|| {
        warn!("Today's cost requested before a cost update is available");
        StatusCode::SERVICE_UNAVAILABLE
    })?;

    Ok(Json(CostResponse {
        gbp: format!("{:.2}", cost.round_dp(2)),
    }))
}

async fn display_status() -> StatusCode {
    warn!("Display status requested, but the endpoint is not implemented");
    StatusCode::NOT_IMPLEMENTED
}

async fn version() -> Json<VersionResponse> {
    Json(VersionResponse {
        schema_version: metadata::schema(),
        compile_time: metadata::compile_time(),
        commit_hash: metadata::short_hash(),
        is_dirty_build: metadata::is_dirty(),
        tag_description: metadata::tag_describe(),
        last_author: metadata::last_author(),
    })
}

async fn press_button(
    Path(button): Path<Button>,
    Extension(button_receivers): Extension<Vec<Addresses>>,
) -> Result<StatusCode, StatusCode> {
    for receiver in button_receivers {
        if let Err(error) = postmaster::send(
            receiver,
            Addresses::HttpAgent,
            Payloads::ButtonPressed(button),
        )
        .await
        {
            warn!(?button, ?receiver, ?error, "Failed to deliver button press");
            return Err(StatusCode::SERVICE_UNAVAILABLE);
        }
    }

    Ok(StatusCode::ACCEPTED)
}
