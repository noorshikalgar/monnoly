//! A month's list: its rows (from regulars and one-offs), its income, and
//! the months ahead.

use axum::Json;
use axum::extract::{Path, Query, State};
use chrono::Local;
use monnoly_core::{
    Every, Month, Status, Verdict, check_amount_or_zero, clean_label, clean_note, verdict,
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::FromRow;

use crate::auth::CurrentUser;
use crate::db::{new_id, now_ms};
use crate::error::{AppError, AppResult};
use crate::routes::account::load_settings;
use crate::state::AppState;

/// The month it is now, in the server's time zone (TZ).
pub fn this_month() -> Month {
    Month::of(Local::now().date_naive())
}

pub fn parse_month(s: &str) -> AppResult<Month> {
    s.parse().map_err(AppError::bad)
}

#[derive(Debug, Serialize, FromRow)]
pub struct Item {
    pub id: String,
    pub month: String,
    pub group_id: String,
    pub regular_id: Option<String>,
    pub name: String,
    pub note: Option<String>,
    pub amount: i64,
    pub due_day: i64,
    pub status: String,
    pub estimated: bool,
    pub carried_from: Option<String>,
    /// From the regular: months between payments (1 for one-offs).
    pub every_months: i64,
    /// From the regular: the amount changes each time.
    pub varies: bool,
}

const ITEM_SELECT: &str = "SELECT i.id, i.month, i.group_id, i.regular_id, i.name, i.note, i.amount, i.due_day, i.status,
        i.estimated, i.carried_from, coalesce(r.every_months, 1) AS every_months, coalesce(r.varies, 0) AS varies
    FROM items i LEFT JOIN regulars r ON r.id = i.regular_id";

#[derive(FromRow)]
struct RegularRow {
    id: String,
    group_id: String,
    name: String,
    note: Option<String>,
    amount: i64,
    varies: bool,
    due_day: i64,
    every_months: i64,
    start_month: String,
    end_month: Option<String>,
}

/// Adds the rows a month is missing: one for every regular that falls in
/// it. A row taken off the list (removed) stays off. Safe to call often.
pub async fn materialize(state: &AppState, month: Month) -> AppResult<()> {
    let regulars: Vec<RegularRow> = sqlx::query_as(
        "SELECT id, group_id, name, note, amount, varies, due_day, every_months, start_month, end_month FROM regulars
         WHERE start_month <= ?1 AND (end_month IS NULL OR end_month >= ?1)
           AND NOT EXISTS (SELECT 1 FROM items WHERE regular_id = regulars.id AND month = ?1)",
    )
    .bind(month.to_string())
    .fetch_all(&state.db)
    .await?;
    let now = now_ms();
    for r in regulars {
        let (Ok(start), Some(every)) = (
            r.start_month.parse::<Month>(),
            Every::new(r.every_months as u32),
        ) else {
            continue;
        };
        let end = r.end_month.as_deref().and_then(|e| e.parse().ok());
        if !every.falls_in(start, end, month) {
            continue;
        }
        // An amount that varies starts from the latest one, as a guess.
        let (amount, estimated) = if r.varies {
            let last: Option<i64> = sqlx::query_scalar(
                "SELECT amount FROM items WHERE regular_id = ? AND month < ? AND removed = 0 ORDER BY month DESC LIMIT 1",
            )
            .bind(&r.id)
            .bind(month.to_string())
            .fetch_optional(&state.db)
            .await?;
            (last.unwrap_or(r.amount), true)
        } else {
            (r.amount, false)
        };
        sqlx::query(
            "INSERT OR IGNORE INTO items (id, month, group_id, regular_id, name, note, amount, due_day, estimated, created_at, updated_at)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(new_id())
        .bind(month.to_string())
        .bind(&r.group_id)
        .bind(&r.id)
        .bind(&r.name)
        .bind(&r.note)
        .bind(amount)
        .bind(r.due_day)
        .bind(estimated)
        .bind(now)
        .bind(now)
        .execute(&state.db)
        .await?;
    }
    Ok(())
}

async fn items_of(state: &AppState, month: Month) -> AppResult<Vec<Item>> {
    Ok(sqlx::query_as(&format!(
        "{ITEM_SELECT} WHERE i.month = ? AND i.removed = 0 ORDER BY i.due_day, i.created_at"
    ))
    .bind(month.to_string())
    .fetch_all(&state.db)
    .await?)
}

pub async fn item(state: &AppState, id: &str) -> AppResult<Item> {
    Ok(
        sqlx::query_as(&format!("{ITEM_SELECT} WHERE i.id = ? AND i.removed = 0"))
            .bind(id)
            .fetch_one(&state.db)
            .await?,
    )
}

/// The income for a month and whether it was set for that month only.
/// Otherwise it is the usual income that applied then (see income_history),
/// or today's usual income when it never changed.
pub async fn income_of(state: &AppState, month: Month, usual: i64) -> AppResult<(i64, bool)> {
    let own: Option<i64> = sqlx::query_scalar("SELECT amount FROM month_income WHERE month = ?")
        .bind(month.to_string())
        .fetch_optional(&state.db)
        .await?;
    if let Some(a) = own {
        return Ok((a, true));
    }
    let then: Option<i64> = sqlx::query_scalar(
        "SELECT amount FROM income_history WHERE month <= ? ORDER BY month DESC LIMIT 1",
    )
    .bind(month.to_string())
    .fetch_optional(&state.db)
    .await?;
    Ok((then.unwrap_or(usual), false))
}

/// The main income plus any other income that comes in `month`.
pub async fn income_total(state: &AppState, month: Month, usual: i64) -> AppResult<i64> {
    let (main, _) = income_of(state, month, usual).await?;
    let extra: i64 = crate::routes::daily::extra_income(state, month)
        .await?
        .iter()
        .map(|i| i.amount)
        .sum();
    Ok(main + extra)
}

#[derive(Serialize)]
pub struct MonthView {
    month: Month,
    /// Today's month, so the app can tell past, present and ahead apart.
    today: Month,
    income: i64,
    /// The income was set for this month only (otherwise it is the usual one).
    income_own: bool,
    cushion_pct: u32,
    items: Vec<Item>,
    /// Other income that comes this month, on top of `income`.
    extra_income: Vec<crate::routes::daily::Income>,
    /// Day-to-day spending this month.
    spent: i64,
}

pub async fn get_month(
    State(state): State<AppState>,
    _user: CurrentUser,
    Path(m): Path<String>,
) -> AppResult<Json<MonthView>> {
    let month = parse_month(&m)?;
    materialize(&state, month).await?;
    let settings = load_settings(&state).await?;
    let (income, income_own) = income_of(&state, month, settings.income).await?;
    Ok(Json(MonthView {
        month,
        today: this_month(),
        income,
        income_own,
        cushion_pct: settings.cushion_pct,
        items: items_of(&state, month).await?,
        extra_income: crate::routes::daily::extra_income(&state, month).await?,
        spent: crate::routes::daily::spent_in(&state, month).await?,
    }))
}

#[derive(Deserialize)]
pub struct IncomeInput {
    /// None: back to the usual income.
    amount: Option<i64>,
}

pub async fn set_income(
    State(state): State<AppState>,
    _user: CurrentUser,
    Path(m): Path<String>,
    Json(req): Json<IncomeInput>,
) -> AppResult<Json<Value>> {
    let month = parse_month(&m)?;
    match req.amount {
        Some(a) => {
            check_amount_or_zero(a).map_err(AppError::bad)?;
            sqlx::query("INSERT INTO month_income (month, amount) VALUES (?, ?) ON CONFLICT (month) DO UPDATE SET amount = excluded.amount")
                .bind(month.to_string())
                .bind(a)
                .execute(&state.db)
                .await?;
        }
        None => {
            sqlx::query("DELETE FROM month_income WHERE month = ?")
                .bind(month.to_string())
                .execute(&state.db)
                .await?;
        }
    }
    Ok(Json(json!({ "ok": true })))
}

#[derive(Serialize)]
pub struct MonthTotals {
    month: Month,
    income: i64,
    /// Everything that goes out (all rows but the adjusted ones).
    out: i64,
    paid: i64,
    left: i64,
    verdict: Verdict,
    /// Rows whose amount is still a guess.
    estimated: i64,
}

#[derive(Deserialize)]
pub struct OutlookQuery {
    from: Option<String>,
    n: Option<u32>,
}

/// Totals for `n` months from `from` (default: this month, 6 months).
pub async fn outlook(
    State(state): State<AppState>,
    _user: CurrentUser,
    Query(q): Query<OutlookQuery>,
) -> AppResult<Json<Vec<MonthTotals>>> {
    let from = q
        .from
        .as_deref()
        .map(parse_month)
        .transpose()?
        .unwrap_or_else(this_month);
    let n = q.n.unwrap_or(6).clamp(1, 24);
    let settings = load_settings(&state).await?;
    let mut out = Vec::new();
    for i in 0..n {
        let month = from.plus_months(i as i32);
        materialize(&state, month).await?;
        let income = income_total(&state, month, settings.income).await?;
        let spent = crate::routes::daily::spent_in(&state, month).await?;
        let (total, paid, estimated): (i64, i64, i64) = sqlx::query_as(
            "SELECT coalesce(sum(CASE WHEN status <> 'adjusted' THEN amount END), 0),
                    coalesce(sum(CASE WHEN status = 'paid' THEN amount END), 0),
                    count(CASE WHEN estimated = 1 AND status <> 'adjusted' THEN 1 END)
             FROM items WHERE month = ? AND removed = 0",
        )
        .bind(month.to_string())
        .fetch_one(&state.db)
        .await?;
        let (total, paid) = (total + spent, paid + spent);
        out.push(MonthTotals {
            month,
            income,
            out: total,
            paid,
            left: income - total,
            verdict: verdict(income, total, settings.cushion_pct),
            estimated,
        });
    }
    Ok(Json(out))
}

// ---- rows -------------------------------------------------------------------------

#[derive(Deserialize)]
pub struct NewItem {
    group_id: String,
    name: String,
    note: Option<String>,
    amount: i64,
    due_day: i64,
}

fn check_day(day: i64) -> AppResult<i64> {
    (1..=31)
        .contains(&day)
        .then_some(day)
        .ok_or_else(|| AppError::bad("the due day must be 1 to 31"))
}

async fn check_group(state: &AppState, id: &str) -> AppResult<()> {
    let found: Option<i64> = sqlx::query_scalar("SELECT 1 FROM groups WHERE id = ?")
        .bind(id)
        .fetch_optional(&state.db)
        .await?;
    found
        .map(|_| ())
        .ok_or_else(|| AppError::bad("unknown group"))
}

/// Adds a row to one month only (a one-off).
pub async fn add_item(
    State(state): State<AppState>,
    _user: CurrentUser,
    Path(m): Path<String>,
    Json(req): Json<NewItem>,
) -> AppResult<Json<Item>> {
    let month = parse_month(&m)?;
    check_group(&state, &req.group_id).await?;
    let id = new_id();
    let now = now_ms();
    sqlx::query(
        "INSERT INTO items (id, month, group_id, name, note, amount, due_day, touched, created_at, updated_at)
         VALUES (?, ?, ?, ?, ?, ?, ?, 1, ?, ?)",
    )
    .bind(&id)
    .bind(month.to_string())
    .bind(&req.group_id)
    .bind(clean_label(&req.name, 60)?)
    .bind(clean_note(req.note.as_deref(), 200)?)
    .bind(check_amount_or_zero(req.amount).map_err(AppError::bad)?)
    .bind(check_day(req.due_day)?)
    .bind(now)
    .bind(now)
    .execute(&state.db)
    .await?;
    item(&state, &id).await.map(Json)
}

#[derive(Deserialize)]
pub struct ItemPatch {
    name: Option<String>,
    /// An empty note clears it.
    note: Option<String>,
    amount: Option<i64>,
    due_day: Option<i64>,
    group_id: Option<String>,
    status: Option<String>,
}

pub async fn update_item(
    State(state): State<AppState>,
    _user: CurrentUser,
    Path(id): Path<String>,
    Json(req): Json<ItemPatch>,
) -> AppResult<Json<Item>> {
    let before = item(&state, &id).await?;
    let now = now_ms();
    let mut tx = state.db.begin().await?;
    if let Some(status) = req.status.as_deref() {
        let status = Status::parse(status).ok_or_else(|| AppError::bad("unknown status"))?;
        sqlx::query("UPDATE items SET status = ?, status_at = ?, updated_at = ? WHERE id = ?")
            .bind(status.as_str())
            .bind(now)
            .bind(now)
            .bind(&id)
            .execute(&mut *tx)
            .await?;
    }
    if let Some(amount) = req.amount {
        let amount = check_amount_or_zero(amount).map_err(AppError::bad)?;
        sqlx::query(
            "UPDATE items SET amount = ?, estimated = 0, touched = 1, updated_at = ? WHERE id = ?",
        )
        .bind(amount)
        .bind(now)
        .bind(&id)
        .execute(&mut *tx)
        .await?;
        // The real amount of a bill that varies is the best guess for the
        // months after it that are still guesses.
        if before.varies {
            if let Some(reg) = &before.regular_id {
                sqlx::query(
                    "UPDATE items SET amount = ?, updated_at = ? WHERE regular_id = ? AND month > ? AND touched = 0
                     AND estimated = 1 AND status = 'todo'",
                )
                .bind(amount)
                .bind(now)
                .bind(reg)
                .bind(&before.month)
                .execute(&mut *tx)
                .await?;
            }
        }
    }
    if req.name.is_some() || req.note.is_some() || req.due_day.is_some() || req.group_id.is_some() {
        let name = req
            .name
            .as_deref()
            .map(|n| clean_label(n, 60))
            .transpose()?;
        let note = req
            .note
            .as_deref()
            .map(|n| clean_note(Some(n), 200))
            .transpose()?;
        let day = req.due_day.map(check_day).transpose()?;
        if let Some(g) = &req.group_id {
            check_group(&state, g).await?;
        }
        sqlx::query(
            "UPDATE items SET name = coalesce(?, name), note = CASE WHEN ? THEN ? ELSE note END,
                 due_day = coalesce(?, due_day), group_id = coalesce(?, group_id), touched = 1, updated_at = ? WHERE id = ?",
        )
        .bind(name)
        .bind(note.is_some())
        .bind(note.flatten())
        .bind(day)
        .bind(&req.group_id)
        .bind(now)
        .bind(&id)
        .execute(&mut *tx)
        .await?;
    }
    tx.commit().await?;
    item(&state, &id).await.map(Json)
}

/// Takes a row off its month. A regular's row is only marked, so it is not
/// added back; a one-off is deleted.
pub async fn remove_item(
    State(state): State<AppState>,
    _user: CurrentUser,
    Path(id): Path<String>,
) -> AppResult<Json<Value>> {
    let it = item(&state, &id).await?;
    if it.regular_id.is_some() {
        sqlx::query("UPDATE items SET removed = 1, updated_at = ? WHERE id = ?")
            .bind(now_ms())
            .bind(&id)
            .execute(&state.db)
            .await?;
    } else {
        sqlx::query("DELETE FROM items WHERE id = ?")
            .bind(&id)
            .execute(&state.db)
            .await?;
    }
    Ok(Json(json!({ "ok": true })))
}

/// Puts a row that was not paid on next month's list too (it is still owed).
pub async fn carry_item(
    State(state): State<AppState>,
    _user: CurrentUser,
    Path(id): Path<String>,
) -> AppResult<Json<Item>> {
    let it = item(&state, &id).await?;
    if it.status != Status::NotPaid.as_str() {
        return Err(AppError::Conflict(
            "only a not-paid row can move to next month".into(),
        ));
    }
    let month = parse_month(&it.month)?;
    let next = month.next().to_string();
    let already: Option<String> = sqlx::query_scalar(
        "SELECT id FROM items WHERE month = ? AND carried_from = ? AND name = ? AND removed = 0",
    )
    .bind(&next)
    .bind(&it.month)
    .bind(&it.name)
    .fetch_optional(&state.db)
    .await?;
    if already.is_some() {
        return Err(AppError::Conflict("already moved to next month".into()));
    }
    let new = new_id();
    let now = now_ms();
    sqlx::query(
        "INSERT INTO items (id, month, group_id, name, note, amount, due_day, touched, carried_from, created_at, updated_at)
         VALUES (?, ?, ?, ?, ?, ?, ?, 1, ?, ?, ?)",
    )
    .bind(&new)
    .bind(&next)
    .bind(&it.group_id)
    .bind(&it.name)
    .bind(&it.note)
    .bind(it.amount)
    .bind(it.due_day)
    .bind(&it.month)
    .bind(now)
    .bind(now)
    .execute(&state.db)
    .await?;
    item(&state, &new).await.map(Json)
}

#[cfg(test)]
pub mod tests {
    use super::*;

    pub async fn state() -> (AppState, tempfile::TempDir) {
        let dir = tempfile::tempdir().unwrap();
        let db = crate::db::open(dir.path()).await.unwrap();
        let cfg = crate::config::Config::from_env().unwrap();
        (AppState::new(db, cfg), dir)
    }

    async fn regular(
        state: &AppState,
        name: &str,
        amount: i64,
        varies: bool,
        every: i64,
        start: &str,
    ) -> String {
        let id = new_id();
        sqlx::query(
            "INSERT INTO regulars (id, group_id, name, amount, varies, due_day, every_months, start_month, created_at, updated_at)
             VALUES (?, 'bills', ?, ?, ?, 10, ?, ?, 0, 0)",
        )
        .bind(&id)
        .bind(name)
        .bind(amount)
        .bind(varies)
        .bind(every)
        .bind(start)
        .execute(&state.db)
        .await
        .unwrap();
        id
    }

    fn m(s: &str) -> Month {
        s.parse().unwrap()
    }

    #[tokio::test]
    async fn months_get_their_regulars_once() {
        let (state, _dir) = state().await;
        regular(&state, "Internet", 99_900, false, 1, "2026-12").await;
        regular(&state, "Car insurance", 1_420_000, false, 12, "2027-01").await;
        materialize(&state, m("2026-12")).await.unwrap();
        materialize(&state, m("2026-12")).await.unwrap();
        let dec = items_of(&state, m("2026-12")).await.unwrap();
        assert_eq!(dec.len(), 1);
        assert_eq!(dec[0].name, "Internet");
        assert!(!dec[0].estimated);
        materialize(&state, m("2027-01")).await.unwrap();
        assert_eq!(items_of(&state, m("2027-01")).await.unwrap().len(), 2);
        materialize(&state, m("2027-02")).await.unwrap();
        assert_eq!(items_of(&state, m("2027-02")).await.unwrap().len(), 1);
        materialize(&state, m("2026-11")).await.unwrap();
        assert!(
            items_of(&state, m("2026-11")).await.unwrap().is_empty(),
            "nothing before the start"
        );
    }

    #[tokio::test]
    async fn varying_amounts_follow_the_latest_real_one() {
        let (state, _dir) = state().await;
        regular(&state, "Electricity", 180_000, true, 1, "2026-12").await;
        materialize(&state, m("2026-12")).await.unwrap();
        materialize(&state, m("2027-01")).await.unwrap();
        let dec = &items_of(&state, m("2026-12")).await.unwrap()[0];
        assert!(dec.estimated);
        // The real December bill comes in.
        let user = CurrentUser {
            id: String::new(),
            username: String::new(),
            display_name: String::new(),
            locale: String::new(),
            theme: String::new(),
            session_id: String::new(),
        };
        let patch = ItemPatch {
            name: None,
            note: None,
            amount: Some(184_000),
            due_day: None,
            group_id: None,
            status: None,
        };
        let Json(after) = update_item(
            State(state.clone()),
            user,
            Path(dec.id.clone()),
            Json(patch),
        )
        .await
        .unwrap();
        assert!(!after.estimated);
        let jan = &items_of(&state, m("2027-01")).await.unwrap()[0];
        assert_eq!(jan.amount, 184_000, "January's guess follows");
        assert!(jan.estimated);
        materialize(&state, m("2027-02")).await.unwrap();
        assert_eq!(
            items_of(&state, m("2027-02")).await.unwrap()[0].amount,
            184_000
        );
    }

    #[tokio::test]
    async fn removed_rows_stay_removed() {
        let (state, _dir) = state().await;
        regular(&state, "NPS", 400_000, false, 1, "2026-12").await;
        materialize(&state, m("2026-12")).await.unwrap();
        let id = items_of(&state, m("2026-12")).await.unwrap()[0].id.clone();
        sqlx::query("UPDATE items SET removed = 1 WHERE id = ?")
            .bind(&id)
            .execute(&state.db)
            .await
            .unwrap();
        materialize(&state, m("2026-12")).await.unwrap();
        assert!(items_of(&state, m("2026-12")).await.unwrap().is_empty());
    }
}
