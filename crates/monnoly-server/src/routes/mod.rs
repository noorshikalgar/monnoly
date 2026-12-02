//! The HTTP API, mounted under `/api`.

use axum::Router;
use axum::routing::{get, post, put};
use tower_http::compression::CompressionLayer;

use crate::state::AppState;

pub mod account;
mod backups;
mod export;
mod groups;
pub mod months;
mod overview;
mod privacy;
mod regulars;

pub fn api() -> Router<AppState> {
    Router::new()
        .route("/health", get(account::health))
        .route("/setup", get(account::setup_status).post(account::setup))
        .route("/auth/login", post(account::login))
        .route("/auth/logout", post(account::logout))
        .route("/me", get(account::me).patch(account::update_me))
        .route("/me/password", post(account::change_password))
        .route(
            "/settings",
            get(account::get_settings).patch(account::update_settings),
        )
        .route("/privacy", get(privacy::status))
        .route(
            "/privacy/pin",
            put(privacy::set_pin).delete(privacy::remove_pin),
        )
        .route("/privacy/unlock", post(privacy::unlock))
        .route("/groups", get(groups::list).post(groups::create))
        .route("/groups/order", put(groups::reorder))
        .route("/groups/{id}", put(groups::update).delete(groups::remove))
        .route("/regulars", get(regulars::list).post(regulars::create))
        .route(
            "/regulars/{id}",
            put(regulars::update).delete(regulars::remove),
        )
        .route("/months/{month}", get(months::get_month))
        .route("/months/{month}/income", put(months::set_income))
        .route("/months/{month}/items", post(months::add_item))
        .route(
            "/items/{id}",
            axum::routing::patch(months::update_item).delete(months::remove_item),
        )
        .route("/items/{id}/carry", post(months::carry_item))
        .route("/outlook", get(months::outlook))
        .route("/overview", get(overview::overview))
        .route("/reflections/{year}", put(overview::save_reflection))
        .route("/export/items.csv", get(export::items_csv))
        .route("/backups", get(backups::backups).post(backups::backup_now))
        .route("/backups/{name}", get(backups::backup_download))
        .layer(CompressionLayer::new())
        // Unknown API paths are a JSON 404, never the web app's index.html.
        .fallback(|| async { crate::error::AppError::NotFound })
}
