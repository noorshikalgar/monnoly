//! Regulars: payments that come back every month, quarter or year. Added
//! once, they appear on every month they fall in.

use axum::Json;
use axum::extract::{Path, State};
use monnoly_core::{Every, Month, check_amount_or_zero, clean_label, clean_note};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::FromRow;

use crate::auth::CurrentUser;
use crate::db::{new_id, now_ms};
use crate::error::{AppError, AppResult};
use crate::routes::months::{parse_month, this_month};
use crate::state::AppState;

#[derive(Debug, Serialize, FromRow)]
pub struct Regular {
    pub id: String,
    pub group_id: String,
    pub name: String,
    pub note: Option<String>,
    pub amount: i64,
    pub varies: bool,
    pub due_day: i64,
    pub every_months: i64,
    pub start_month: String,
    pub end_month: Option<String>,
}

const SELECT: &str = "SELECT id, group_id, name, note, amount, varies, due_day, every_months, start_month, end_month FROM regulars";

pub async fn list(
    State(state): State<AppState>,
    _user: CurrentUser,
) -> AppResult<Json<Vec<Regular>>> {
    Ok(Json(
        sqlx::query_as(&format!("{SELECT} ORDER BY due_day, name COLLATE NOCASE"))
            .fetch_all(&state.db)
            .await?,
    ))
}

#[derive(Deserialize)]
pub struct RegularInput {
    group_id: String,
    name: String,
    note: Option<String>,
    amount: i64,
    #[serde(default)]
    varies: bool,
    due_day: i64,
    #[serde(default = "one")]
    every_months: u32,
    /// Default: this month.
    start_month: Option<String>,
    /// The last month it is paid; none means it keeps going.
    end_month: Option<String>,
}

fn one() -> u32 {
    1
}

struct Clean {
    name: String,
    note: Option<String>,
    amount: i64,
    due_day: i64,
    every: Every,
    start: Month,
    end: Option<Month>,
}

async fn clean(state: &AppState, req: &RegularInput) -> AppResult<Clean> {
    let found: Option<i64> = sqlx::query_scalar("SELECT 1 FROM groups WHERE id = ?")
        .bind(&req.group_id)
        .fetch_optional(&state.db)
        .await?;
    if found.is_none() {
        return Err(AppError::bad("unknown group"));
    }
    if !(1..=31).contains(&req.due_day) {
        return Err(AppError::bad("the due day must be 1 to 31"));
    }
    let every = Every::new(req.every_months)
        .ok_or_else(|| AppError::bad("every must be 1, 2, 3, 6 or 12 months"))?;
    let start = req
        .start_month
        .as_deref()
        .map(parse_month)
        .transpose()?
        .unwrap_or_else(this_month);
    let end = req.end_month.as_deref().map(parse_month).transpose()?;
    if end.is_some_and(|e| e < start) {
        return Err(AppError::bad("the last month comes before the first"));
    }
    Ok(Clean {
        name: clean_label(&req.name, 60)?,
        note: clean_note(req.note.as_deref(), 200)?,
        amount: check_amount_or_zero(req.amount).map_err(AppError::bad)?,
        due_day: req.due_day,
        every,
        start,
        end,
    })
}

async fn one_regular(state: &AppState, id: &str) -> AppResult<Regular> {
    Ok(sqlx::query_as(&format!("{SELECT} WHERE id = ?"))
        .bind(id)
        .fetch_one(&state.db)
        .await?)
}

pub async fn create(
    State(state): State<AppState>,
    _user: CurrentUser,
    Json(req): Json<RegularInput>,
) -> AppResult<Json<Regular>> {
    let c = clean(&state, &req).await?;
    let id = new_id();
    let now = now_ms();
    sqlx::query(
        "INSERT INTO regulars (id, group_id, name, note, amount, varies, due_day, every_months, start_month, end_month, created_at, updated_at)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(&id)
    .bind(&req.group_id)
    .bind(&c.name)
    .bind(&c.note)
    .bind(c.amount)
    .bind(req.varies)
    .bind(c.due_day)
    .bind(c.every.months())
    .bind(c.start.to_string())
    .bind(c.end.map(|e| e.to_string()))
    .bind(now)
    .bind(now)
    .execute(&state.db)
    .await?;
    one_regular(&state, &id).await.map(Json)
}

/// Rows from this month on that nobody has touched yet: they are dropped
/// and made again from the regular as it is now, the next time their month
/// is opened. Paid, adjusted and hand-edited rows are left as they are.
async fn forget_untouched(tx: &mut sqlx::SqliteConnection, id: &str) -> AppResult<()> {
    sqlx::query("DELETE FROM items WHERE regular_id = ? AND month >= ? AND touched = 0 AND status = 'todo' AND removed = 0")
        .bind(id)
        .bind(this_month().to_string())
        .execute(&mut *tx)
        .await?;
    Ok(())
}

pub async fn update(
    State(state): State<AppState>,
    _user: CurrentUser,
    Path(id): Path<String>,
    Json(req): Json<RegularInput>,
) -> AppResult<Json<Regular>> {
    let c = clean(&state, &req).await?;
    let mut tx = state.db.begin().await?;
    let done = sqlx::query(
        "UPDATE regulars SET group_id = ?, name = ?, note = ?, amount = ?, varies = ?, due_day = ?, every_months = ?,
             start_month = ?, end_month = ?, updated_at = ? WHERE id = ?",
    )
    .bind(&req.group_id)
    .bind(&c.name)
    .bind(&c.note)
    .bind(c.amount)
    .bind(req.varies)
    .bind(c.due_day)
    .bind(c.every.months())
    .bind(c.start.to_string())
    .bind(c.end.map(|e| e.to_string()))
    .bind(now_ms())
    .bind(&id)
    .execute(&mut *tx)
    .await?;
    if done.rows_affected() == 0 {
        return Err(AppError::NotFound);
    }
    forget_untouched(&mut tx, &id).await?;
    tx.commit().await?;
    one_regular(&state, &id).await.map(Json)
}

/// Stops a regular. Months already dealt with keep their rows (as one-offs);
/// untouched rows from this month on go.
pub async fn remove(
    State(state): State<AppState>,
    _user: CurrentUser,
    Path(id): Path<String>,
) -> AppResult<Json<Value>> {
    let mut tx = state.db.begin().await?;
    forget_untouched(&mut tx, &id).await?;
    sqlx::query("DELETE FROM items WHERE regular_id = ? AND removed = 1")
        .bind(&id)
        .execute(&mut *tx)
        .await?;
    let done = sqlx::query("DELETE FROM regulars WHERE id = ?")
        .bind(&id)
        .execute(&mut *tx)
        .await?;
    if done.rows_affected() == 0 {
        return Err(AppError::NotFound);
    }
    tx.commit().await?;
    Ok(Json(json!({ "ok": true })))
}
