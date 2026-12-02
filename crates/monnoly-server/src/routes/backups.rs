//! Backups: list snapshots, take one now, download one.

use axum::Json;
use axum::extract::{Path, State};
use serde::Serialize;

use crate::auth::CurrentUser;
use crate::error::{AppError, AppResult};
use crate::state::AppState;

#[derive(Serialize)]
pub struct BackupInfo {
    /// Hours between automatic snapshots (0: off).
    every_hours: u32,
    keep: usize,
    items: Vec<crate::backup::BackupFile>,
}

pub async fn backups(
    State(state): State<AppState>,
    _user: CurrentUser,
) -> AppResult<Json<BackupInfo>> {
    let items = crate::backup::list(&state.cfg.backup_dir)
        .await
        .map_err(AppError::Internal)?;
    Ok(Json(BackupInfo {
        every_hours: state.cfg.backup_hours,
        keep: state.cfg.backup_keep,
        items,
    }))
}

/// Takes a snapshot now.
pub async fn backup_now(
    State(state): State<AppState>,
    _user: CurrentUser,
) -> AppResult<Json<crate::backup::BackupFile>> {
    let file = crate::backup::snapshot(&state.db, &state.cfg.backup_dir)
        .await
        .map_err(AppError::Internal)?;
    crate::backup::prune(&state.cfg.backup_dir, state.cfg.backup_keep.max(1))
        .await
        .map_err(AppError::Internal)?;
    tracing::info!(name = %file.name, "backup taken");
    Ok(Json(file))
}

/// Downloads one snapshot. Only names the backup folder could hold are
/// accepted, so nothing outside it can be asked for.
pub async fn backup_download(
    State(state): State<AppState>,
    _user: CurrentUser,
    Path(name): Path<String>,
) -> AppResult<axum::response::Response> {
    use axum::http::header;
    use axum::response::IntoResponse;
    let path =
        crate::backup::backup_path(&state.cfg.backup_dir, &name).ok_or(AppError::NotFound)?;
    let bytes = tokio::fs::read(&path)
        .await
        .map_err(|_| AppError::NotFound)?;
    tracing::info!(%name, "backup downloaded");
    Ok((
        [
            (header::CONTENT_TYPE, "application/vnd.sqlite3".to_owned()),
            (
                header::CONTENT_DISPOSITION,
                format!("attachment; filename=\"{name}\""),
            ),
            (header::CACHE_CONTROL, "no-store".to_owned()),
        ],
        bytes,
    )
        .into_response())
}
