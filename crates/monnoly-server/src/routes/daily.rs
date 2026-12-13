//! Other income (regular or once) and day-to-day spending in categories.

use axum::Json;
use axum::extract::{Path, Query, State};
use chrono::{Datelike, NaiveDate};
use monnoly_core::{Every, Month, check_amount, clean_label, clean_note};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::FromRow;

use crate::auth::CurrentUser;
use crate::db::{new_id, now_ms};
use crate::error::{AppError, AppResult};
use crate::routes::groups::{clean_color, clean_icon};
use crate::routes::months::{parse_month, this_month};
use crate::state::AppState;

// ---- other income ---------------------------------------------------------------

#[derive(Debug, Serialize, FromRow)]
pub struct Income {
    pub id: String,
    pub name: String,
    pub note: Option<String>,
    pub amount: i64,
    /// 0 = once, in start_month.
    pub every_months: i64,
    pub start_month: String,
    pub end_month: Option<String>,
}

impl Income {
    fn falls_in(&self, month: Month) -> bool {
        let Ok(start) = self.start_month.parse::<Month>() else {
            return false;
        };
        if self.every_months == 0 {
            return start == month;
        }
        let end = self.end_month.as_deref().and_then(|e| e.parse().ok());
        Every::new(self.every_months as u32).is_some_and(|e| e.falls_in(start, end, month))
    }
}

async fn all_incomes(state: &AppState) -> AppResult<Vec<Income>> {
    Ok(sqlx::query_as(
        "SELECT id, name, note, amount, every_months, start_month, end_month FROM incomes
         ORDER BY every_months = 0, start_month DESC, name COLLATE NOCASE",
    )
    .fetch_all(&state.db)
    .await?)
}

/// The other income that comes in `month`.
pub async fn extra_income(state: &AppState, month: Month) -> AppResult<Vec<Income>> {
    Ok(all_incomes(state)
        .await?
        .into_iter()
        .filter(|i| i.falls_in(month))
        .collect())
}

pub async fn list_incomes(
    State(state): State<AppState>,
    _user: CurrentUser,
) -> AppResult<Json<Vec<Income>>> {
    all_incomes(&state).await.map(Json)
}

#[derive(Deserialize)]
pub struct IncomeInput {
    name: String,
    note: Option<String>,
    amount: i64,
    every_months: u32,
    start_month: String,
    end_month: Option<String>,
}

struct CleanIncome {
    name: String,
    note: Option<String>,
    amount: i64,
    every: i64,
    start: Month,
    end: Option<Month>,
}

fn clean_income(req: &IncomeInput) -> AppResult<CleanIncome> {
    let name = clean_label(&req.name, 60)?;
    let note = clean_note(req.note.as_deref(), 200)?;
    let amount = check_amount(req.amount).map_err(AppError::bad)?;
    if req.every_months != 0 && Every::new(req.every_months).is_none() {
        return Err(AppError::bad(
            "income comes once, or every 1, 2, 3, 6 or 12 months",
        ));
    }
    let start = parse_month(&req.start_month)?;
    let end = match req.end_month.as_deref().filter(|e| !e.is_empty()) {
        Some(e) if req.every_months != 0 => Some(parse_month(e)?),
        _ => None,
    };
    if end.is_some_and(|e| e < start) {
        return Err(AppError::bad("the last month is before the first"));
    }
    Ok(CleanIncome {
        name,
        note,
        amount,
        every: i64::from(req.every_months),
        start,
        end,
    })
}

async fn one_income(state: &AppState, id: &str) -> AppResult<Income> {
    Ok(sqlx::query_as("SELECT id, name, note, amount, every_months, start_month, end_month FROM incomes WHERE id = ?")
        .bind(id)
        .fetch_one(&state.db)
        .await?)
}

pub async fn create_income(
    State(state): State<AppState>,
    _user: CurrentUser,
    Json(req): Json<IncomeInput>,
) -> AppResult<Json<Income>> {
    let c = clean_income(&req)?;
    let (id, now) = (new_id(), now_ms());
    sqlx::query(
        "INSERT INTO incomes (id, name, note, amount, every_months, start_month, end_month, created_at, updated_at)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(&id)
    .bind(&c.name)
    .bind(&c.note)
    .bind(c.amount)
    .bind(c.every)
    .bind(c.start.to_string())
    .bind(c.end.map(|e| e.to_string()))
    .bind(now)
    .bind(now)
    .execute(&state.db)
    .await?;
    one_income(&state, &id).await.map(Json)
}

pub async fn update_income(
    State(state): State<AppState>,
    _user: CurrentUser,
    Path(id): Path<String>,
    Json(req): Json<IncomeInput>,
) -> AppResult<Json<Income>> {
    let c = clean_income(&req)?;
    let done = sqlx::query(
        "UPDATE incomes SET name = ?, note = ?, amount = ?, every_months = ?, start_month = ?, end_month = ?, updated_at = ?
         WHERE id = ?",
    )
    .bind(&c.name)
    .bind(&c.note)
    .bind(c.amount)
    .bind(c.every)
    .bind(c.start.to_string())
    .bind(c.end.map(|e| e.to_string()))
    .bind(now_ms())
    .bind(&id)
    .execute(&state.db)
    .await?;
    if done.rows_affected() == 0 {
        return Err(AppError::NotFound);
    }
    one_income(&state, &id).await.map(Json)
}

pub async fn remove_income(
    State(state): State<AppState>,
    _user: CurrentUser,
    Path(id): Path<String>,
) -> AppResult<Json<Value>> {
    let done = sqlx::query("DELETE FROM incomes WHERE id = ?")
        .bind(&id)
        .execute(&state.db)
        .await?;
    if done.rows_affected() == 0 {
        return Err(AppError::NotFound);
    }
    Ok(Json(json!({ "ok": true })))
}

// ---- spending categories -----------------------------------------------------------

#[derive(Debug, Serialize, FromRow)]
pub struct Category {
    pub id: String,
    pub name: String,
    pub icon: String,
    pub color: String,
    pub position: i64,
    pub hidden: bool,
}

pub async fn list_categories(
    State(state): State<AppState>,
    _user: CurrentUser,
) -> AppResult<Json<Vec<Category>>> {
    Ok(Json(
        sqlx::query_as("SELECT id, name, icon, color, position, hidden FROM spend_categories ORDER BY position, created_at")
            .fetch_all(&state.db)
            .await?,
    ))
}

#[derive(Deserialize)]
pub struct CategoryInput {
    name: String,
    icon: String,
    color: String,
    #[serde(default)]
    hidden: bool,
}

async fn one_category(state: &AppState, id: &str) -> AppResult<Category> {
    Ok(sqlx::query_as(
        "SELECT id, name, icon, color, position, hidden FROM spend_categories WHERE id = ?",
    )
    .bind(id)
    .fetch_one(&state.db)
    .await?)
}

pub async fn create_category(
    State(state): State<AppState>,
    _user: CurrentUser,
    Json(req): Json<CategoryInput>,
) -> AppResult<Json<Category>> {
    let name = clean_label(&req.name, 40)?;
    let n: i64 = sqlx::query_scalar("SELECT count(*) FROM spend_categories")
        .fetch_one(&state.db)
        .await?;
    if n >= 50 {
        return Err(AppError::bad("at most 50 categories"));
    }
    let id = new_id();
    sqlx::query(
        "INSERT INTO spend_categories (id, name, icon, color, position, hidden, created_at)
         VALUES (?, ?, ?, ?, (SELECT coalesce(max(position), -1) + 1 FROM spend_categories), ?, ?)",
    )
    .bind(&id)
    .bind(name)
    .bind(clean_icon(&req.icon)?)
    .bind(clean_color(&req.color)?)
    .bind(req.hidden)
    .bind(now_ms())
    .execute(&state.db)
    .await?;
    one_category(&state, &id).await.map(Json)
}

pub async fn update_category(
    State(state): State<AppState>,
    _user: CurrentUser,
    Path(id): Path<String>,
    Json(req): Json<CategoryInput>,
) -> AppResult<Json<Category>> {
    let name = clean_label(&req.name, 40)?;
    let done = sqlx::query(
        "UPDATE spend_categories SET name = ?, icon = ?, color = ?, hidden = ? WHERE id = ?",
    )
    .bind(name)
    .bind(clean_icon(&req.icon)?)
    .bind(clean_color(&req.color)?)
    .bind(req.hidden)
    .bind(&id)
    .execute(&state.db)
    .await?;
    if done.rows_affected() == 0 {
        return Err(AppError::NotFound);
    }
    one_category(&state, &id).await.map(Json)
}

/// Removes a category nothing was spent in; one with history can be hidden.
pub async fn remove_category(
    State(state): State<AppState>,
    _user: CurrentUser,
    Path(id): Path<String>,
) -> AppResult<Json<Value>> {
    let used: i64 = sqlx::query_scalar("SELECT count(*) FROM spends WHERE category_id = ?")
        .bind(&id)
        .fetch_one(&state.db)
        .await?;
    if used > 0 {
        return Err(AppError::Conflict(
            "money was spent in this category; hide it instead".into(),
        ));
    }
    let done = sqlx::query("DELETE FROM spend_categories WHERE id = ?")
        .bind(&id)
        .execute(&state.db)
        .await?;
    if done.rows_affected() == 0 {
        return Err(AppError::NotFound);
    }
    Ok(Json(json!({ "ok": true })))
}

// ---- spending ------------------------------------------------------------------------

#[derive(Debug, Serialize, FromRow)]
pub struct Spend {
    pub id: String,
    pub date: String,
    pub category_id: String,
    pub amount: i64,
    pub note: Option<String>,
}

/// Total spent in `month`.
pub async fn spent_in(state: &AppState, month: Month) -> AppResult<i64> {
    Ok(
        sqlx::query_scalar(
            "SELECT coalesce(sum(amount), 0) FROM spends WHERE date BETWEEN ? AND ?",
        )
        .bind(month.first_day().to_string())
        .bind(month.last_day().to_string())
        .fetch_one(&state.db)
        .await?,
    )
}

#[derive(Deserialize)]
pub struct SpendQuery {
    month: Option<String>,
}

pub async fn list_spends(
    State(state): State<AppState>,
    _user: CurrentUser,
    Query(q): Query<SpendQuery>,
) -> AppResult<Json<Vec<Spend>>> {
    let month = q
        .month
        .as_deref()
        .map(parse_month)
        .transpose()?
        .unwrap_or_else(this_month);
    Ok(Json(
        sqlx::query_as(
            "SELECT id, date, category_id, amount, note FROM spends WHERE date BETWEEN ? AND ?
             ORDER BY date DESC, created_at DESC",
        )
        .bind(month.first_day().to_string())
        .bind(month.last_day().to_string())
        .fetch_all(&state.db)
        .await?,
    ))
}

#[derive(Deserialize)]
pub struct SpendInput {
    date: String,
    category_id: String,
    amount: i64,
    note: Option<String>,
}

async fn clean_spend(
    state: &AppState,
    req: &SpendInput,
) -> AppResult<(NaiveDate, i64, Option<String>)> {
    let date = NaiveDate::parse_from_str(&req.date, "%Y-%m-%d")
        .ok()
        .filter(|d| (2000..=2100).contains(&d.year()))
        .ok_or_else(|| AppError::bad("the date is not a date"))?;
    let amount = check_amount(req.amount).map_err(AppError::bad)?;
    let note = clean_note(req.note.as_deref(), 200)?;
    let known: i64 = sqlx::query_scalar("SELECT count(*) FROM spend_categories WHERE id = ?")
        .bind(&req.category_id)
        .fetch_one(&state.db)
        .await?;
    if known == 0 {
        return Err(AppError::bad("unknown category"));
    }
    Ok((date, amount, note))
}

async fn one_spend(state: &AppState, id: &str) -> AppResult<Spend> {
    Ok(
        sqlx::query_as("SELECT id, date, category_id, amount, note FROM spends WHERE id = ?")
            .bind(id)
            .fetch_one(&state.db)
            .await?,
    )
}

pub async fn create_spend(
    State(state): State<AppState>,
    _user: CurrentUser,
    Json(req): Json<SpendInput>,
) -> AppResult<Json<Spend>> {
    let (date, amount, note) = clean_spend(&state, &req).await?;
    let (id, now) = (new_id(), now_ms());
    sqlx::query("INSERT INTO spends (id, date, category_id, amount, note, created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?)")
        .bind(&id)
        .bind(date.to_string())
        .bind(&req.category_id)
        .bind(amount)
        .bind(&note)
        .bind(now)
        .bind(now)
        .execute(&state.db)
        .await?;
    one_spend(&state, &id).await.map(Json)
}

pub async fn update_spend(
    State(state): State<AppState>,
    _user: CurrentUser,
    Path(id): Path<String>,
    Json(req): Json<SpendInput>,
) -> AppResult<Json<Spend>> {
    let (date, amount, note) = clean_spend(&state, &req).await?;
    let done = sqlx::query("UPDATE spends SET date = ?, category_id = ?, amount = ?, note = ?, updated_at = ? WHERE id = ?")
        .bind(date.to_string())
        .bind(&req.category_id)
        .bind(amount)
        .bind(&note)
        .bind(now_ms())
        .bind(&id)
        .execute(&state.db)
        .await?;
    if done.rows_affected() == 0 {
        return Err(AppError::NotFound);
    }
    one_spend(&state, &id).await.map(Json)
}

pub async fn remove_spend(
    State(state): State<AppState>,
    _user: CurrentUser,
    Path(id): Path<String>,
) -> AppResult<Json<Value>> {
    let done = sqlx::query("DELETE FROM spends WHERE id = ?")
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
    use crate::routes::months::tests::state;

    fn m(s: &str) -> Month {
        s.parse().unwrap()
    }

    async fn add_income(st: &AppState, every: i64, start: &str, end: Option<&str>, amount: i64) {
        sqlx::query("INSERT INTO incomes (id, name, amount, every_months, start_month, end_month, created_at, updated_at) VALUES (?, 'x', ?, ?, ?, ?, 0, 0)")
            .bind(new_id())
            .bind(amount)
            .bind(every)
            .bind(start)
            .bind(end)
            .execute(&st.db)
            .await
            .unwrap();
    }

    #[tokio::test]
    async fn other_income_falls_in_its_months() {
        let (st, _dir) = state().await;
        add_income(&st, 1, "2030-01", Some("2030-03"), 500_000).await; // rent, Jan to Mar
        add_income(&st, 0, "2030-02", None, 100_000).await; // a bonus in Feb
        add_income(&st, 3, "2030-01", None, 20_000).await; // interest every quarter
        let total = |v: Vec<Income>| v.iter().map(|i| i.amount).sum::<i64>();
        assert_eq!(
            total(extra_income(&st, m("2030-01")).await.unwrap()),
            520_000
        );
        assert_eq!(
            total(extra_income(&st, m("2030-02")).await.unwrap()),
            600_000
        );
        assert_eq!(
            total(extra_income(&st, m("2030-04")).await.unwrap()),
            20_000,
            "rent ended, interest again"
        );
        assert_eq!(total(extra_income(&st, m("2029-12")).await.unwrap()), 0);
    }

    #[tokio::test]
    async fn spending_adds_up_by_month() {
        let (st, _dir) = state().await;
        for (d, a) in [
            ("2030-01-01", 10_000),
            ("2030-01-31", 2_550),
            ("2030-02-01", 999),
        ] {
            sqlx::query("INSERT INTO spends (id, date, category_id, amount, created_at, updated_at) VALUES (?, ?, 'food', ?, 0, 0)")
                .bind(new_id())
                .bind(d)
                .bind(a)
                .execute(&st.db)
                .await
                .unwrap();
        }
        assert_eq!(spent_in(&st, m("2030-01")).await.unwrap(), 12_550);
        assert_eq!(spent_in(&st, m("2030-02")).await.unwrap(), 999);
    }
}
