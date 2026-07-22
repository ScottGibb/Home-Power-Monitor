use axum::{Extension, extract::Path, http::StatusCode, response::Json};
use tracing::warn;

use crate::{
    agents::{Addresses, Payloads, inputs::buttons::Button, screen::ui_display::ScreenMessage},
    postmaster,
};

use super::super::types::DisplayRequest;

pub(super) async fn set_display(
    Extension(screen_receivers): Extension<Vec<Addresses>>,
    Json(request): Json<DisplayRequest>,
) -> Result<StatusCode, StatusCode> {
    let message = match request {
        DisplayRequest::Custom { title, content } => ScreenMessage::Custom { title, content },
        DisplayRequest::Error { message } => ScreenMessage::Error(message),
    };

    if screen_receivers.is_empty() {
        warn!("Display update requested, but no screen receivers are configured");
        return Err(StatusCode::SERVICE_UNAVAILABLE);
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
            return Err(StatusCode::SERVICE_UNAVAILABLE);
        }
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
