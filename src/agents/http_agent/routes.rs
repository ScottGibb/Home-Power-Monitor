use axum::{
    Extension, Router,
    routing::{get, post},
};

use crate::agents::Addresses;

use super::HttpState;

mod gets;
mod posts;

pub struct RouterConfig {
    pub screen_receivers: Vec<Addresses>,
}

pub fn router(state: HttpState, config: RouterConfig) -> Router {
    Router::new()
        .route("/api/v1/power/instant", get(gets::instant_power))
        .route("/api/v1/power/average", get(gets::average_power))
        .route("/api/v1/energy/today", get(gets::energy_today))
        .route("/api/v1/energy/lifetime", get(gets::energy_lifetime))
        .route("/api/v1/cost/today", get(gets::cost_today))
        .route(
            "/api/v1/display",
            get(gets::display_status).post(posts::set_display),
        )
        .route("/api/v1/buttons/{button}", post(posts::press_button))
        .route("/version", get(gets::version))
        .layer(Extension(config.screen_receivers))
        .with_state(state)
}
