use axum::{
    Extension,
    extract::{Path, rejection::JsonRejection},
    http::StatusCode,
    response::Json,
};
use tracing::warn;

use crate::{
    agents::{Addresses, Payloads, inputs::buttons::Button, screen::screen_message::ScreenMessage},
    postmaster,
};

use super::super::types::ErrorResponse;

type DisplayError = (StatusCode, Json<ErrorResponse>);

pub(super) async fn set_display(
    Extension(screen_receivers): Extension<Vec<Addresses>>,
    payload: Result<Json<ScreenMessage>, JsonRejection>,
) -> Result<StatusCode, DisplayError> {
    let Json(message) = payload.map_err(|rejection| {
        let error = rejection.body_text();
        warn!(%error, "Malformed display update requested");
        (
            StatusCode::BAD_REQUEST,
            Json(ErrorResponse {
                error: format!("Malformed display message: {error}"),
            }),
        )
    })?;

    if screen_receivers.is_empty() {
        warn!("Display update requested, but no screen receivers are configured");
        return Err((
            StatusCode::SERVICE_UNAVAILABLE,
            Json(ErrorResponse {
                error: "No screen receivers are configured".to_string(),
            }),
        ));
    }

    for receiver in screen_receivers {
        if let Err(error) = postmaster::send(
            receiver,
            Addresses::HttpAgent,
            Payloads::ScreenUpdate(message.clone()),
        )
        .await
        {
            warn!(?receiver, ?error, "Failed to deliver display update");
            return Err((
                StatusCode::SERVICE_UNAVAILABLE,
                Json(ErrorResponse {
                    error: "Failed to deliver display update".to_string(),
                }),
            ));
        }
    }

    if let Err(error) = postmaster::send(
        Addresses::HttpAgent,
        Addresses::HttpAgent,
        Payloads::ScreenUpdate(message),
    )
    .await
    {
        warn!(?error, "Failed to update HTTP display state");
        return Err((
            StatusCode::SERVICE_UNAVAILABLE,
            Json(ErrorResponse {
                error: "Failed to update HTTP display state".to_string(),
            }),
        ));
    }

    Ok(StatusCode::ACCEPTED)
}

pub(super) async fn press_button(
    Path(button): Path<Button>,
    Extension(screen_receivers): Extension<Vec<Addresses>>,
) -> Result<StatusCode, StatusCode> {
    if screen_receivers.is_empty() {
        warn!(
            ?button,
            "Button press requested, but no screen receivers are configured"
        );
        return Err(StatusCode::SERVICE_UNAVAILABLE);
    }

    for receiver in screen_receivers {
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
