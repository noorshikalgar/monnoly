//! Groups: how a month's list is split up (credit cards, home, savings...).

use axum::Json;
use axum::extract::{Path, State};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::FromRow;

use crate::auth::CurrentUser;
use crate::db::{new_id, now_ms};
use crate::error::{AppError, AppResult};
use crate::state::AppState;

/// Icons the web app knows how to draw.
pub const ICONS: &[&str] = &[
    "credit-card",
    "house",
    "sprout",
    "zap",
    "wifi",
    "smartphone",
    "car",
    "graduation-cap",
    "heart-pulse",
    "landmark",
    "piggy-bank",
    "shield",
    "users",
    "shopping-cart",
    "plane",
    "gift",
    "wallet",
    "receipt",
    "utensils",
    "shopping-bag",
    "film",
    "bus",
    "coffee",
    "shirt",
];

#[derive(Debug, Serialize, FromRow)]
pub struct Group {
    pub id: String,
    pub name: String,
    pub icon: String,
    pub color: String,
    pub position: i64,
}

pub async fn list(
    State(state): State<AppState>,
    _user: CurrentUser,
) -> AppResult<Json<Vec<Group>>> {
    Ok(Json(
        sqlx::query_as(
            "SELECT id, name, icon, color, position FROM groups ORDER BY position, created_at",
        )
        .fetch_all(&state.db)
        .await?,
    ))
}

pub(crate) fn clean_icon(icon: &str) -> AppResult<&str> {
    ICONS
        .contains(&icon)
        .then_some(icon)
        .ok_or_else(|| AppError::bad("unknown icon"))
}

pub(crate) fn clean_color(color: &str) -> AppResult<&str> {
    let ok = color.len() == 7
        && color.starts_with('#')
        && color[1..].chars().all(|c| c.is_ascii_hexdigit());
    ok.then_some(color)
        .ok_or_else(|| AppError::bad("a colour looks like #4338ca"))
}

#[derive(Deserialize)]
pub struct GroupInput {
    name: String,
    icon: String,
    color: String,
}

pub async fn create(
    State(state): State<AppState>,
    _user: CurrentUser,
    Json(req): Json<GroupInput>,
) -> AppResult<Json<Group>> {
    let name = monnoly_core::clean_label(&req.name, 40)?;
    let id = new_id();
    sqlx::query(
        "INSERT INTO groups (id, name, icon, color, position, created_at)
         VALUES (?, ?, ?, ?, (SELECT coalesce(max(position), -1) + 1 FROM groups), ?)",
    )
    .bind(&id)
    .bind(name)
    .bind(clean_icon(&req.icon)?)
    .bind(clean_color(&req.color)?)
    .bind(now_ms())
    .execute(&state.db)
    .await?;
    one(&state, &id).await.map(Json)
}

async fn one(state: &AppState, id: &str) -> AppResult<Group> {
    Ok(
        sqlx::query_as("SELECT id, name, icon, color, position FROM groups WHERE id = ?")
            .bind(id)
            .fetch_one(&state.db)
            .await?,
    )
}

pub async fn update(
    State(state): State<AppState>,
    _user: CurrentUser,
    Path(id): Path<String>,
    Json(req): Json<GroupInput>,
) -> AppResult<Json<Group>> {
    let name = monnoly_core::clean_label(&req.name, 40)?;
    let done = sqlx::query("UPDATE groups SET name = ?, icon = ?, color = ? WHERE id = ?")
        .bind(name)
        .bind(clean_icon(&req.icon)?)
        .bind(clean_color(&req.color)?)
        .bind(&id)
        .execute(&state.db)
        .await?;
    if done.rows_affected() == 0 {
        return Err(AppError::NotFound);
    }
    one(&state, &id).await.map(Json)
}

/// Puts the groups in the given order.
pub async fn reorder(
    State(state): State<AppState>,
    _user: CurrentUser,
    Json(ids): Json<Vec<String>>,
) -> AppResult<Json<Value>> {
    let mut tx = state.db.begin().await?;
    for (i, id) in ids.iter().enumerate() {
        sqlx::query("UPDATE groups SET position = ? WHERE id = ?")
            .bind(i as i64)
            .bind(id)
            .execute(&mut *tx)
            .await?;
    }
    tx.commit().await?;
    Ok(Json(json!({ "ok": true })))
}

/// Deletes an empty group. A group still holding payments is kept: move or
/// delete them first, so nothing disappears by surprise.
pub async fn remove(
    State(state): State<AppState>,
    _user: CurrentUser,
    Path(id): Path<String>,
) -> AppResult<Json<Value>> {
    let used: i64 = sqlx::query_scalar(
        "SELECT (SELECT count(*) FROM regulars WHERE group_id = ?1) + (SELECT count(*) FROM items WHERE group_id = ?1)",
    )
    .bind(&id)
    .fetch_one(&state.db)
    .await?;
    if used > 0 {
        return Err(AppError::Conflict(
            "this group still has payments in it".into(),
        ));
    }
    let done = sqlx::query("DELETE FROM groups WHERE id = ?")
        .bind(&id)
        .execute(&state.db)
        .await?;
    if done.rows_affected() == 0 {
        return Err(AppError::NotFound);
    }
    Ok(Json(json!({ "ok": true })))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colours_and_icons() {
        assert!(clean_color("#4338ca").is_ok());
        assert!(clean_color("4338ca").is_err());
        assert!(clean_color("#4338zz").is_err());
        assert!(clean_icon("sprout").is_ok());
        assert!(clean_icon("<script>").is_err());
    }
}
