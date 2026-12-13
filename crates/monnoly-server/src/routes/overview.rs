//! Looking back: a year month by month, where the money went, the last five
//! years side by side, and the person's own notes on the year.
//!
//! Only months that have rows count (months the person opened). Nothing is
//! filled in or guessed for months without rows: a gap stays a gap. Months
//! still ahead in the current year are sent too, marked `ahead`, so the year
//! can be drawn whole; they never count in "so far" totals.

use std::collections::{BTreeMap, HashMap};

use axum::Json;
use axum::extract::{Path, Query, State};
use monnoly_core::{Month, Verdict, clean_note, verdict};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

use crate::auth::CurrentUser;
use crate::db::now_ms;
use crate::error::{AppError, AppResult};
use crate::routes::account::load_settings;
use crate::routes::months::{income_total, materialize, this_month};
use crate::state::AppState;

const YEARS_BACK: i32 = 5;

#[derive(Deserialize)]
pub struct OverviewQuery {
    year: Option<i32>,
}

#[derive(Serialize, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    Past,
    Current,
    Ahead,
}

#[derive(Serialize, Debug)]
pub struct MonthStat {
    month: Month,
    kind: Kind,
    /// The month has rows. Without them every amount below is 0 and means
    /// "not tracked", not "nothing went out".
    has_data: bool,
    income: i64,
    /// Everything that goes out: paid, to pay and not paid (not adjusted).
    out: i64,
    paid: i64,
    adjusted: i64,
    not_paid: i64,
    /// What goes out, per group id.
    by_group: BTreeMap<String, i64>,
    verdict: Option<Verdict>,
}

#[derive(Serialize, Debug)]
pub struct RowStat {
    name: String,
    group_id: String,
    /// This year, in the months that count (see `upto`).
    total: i64,
    /// The same months of last year.
    prev_total: i64,
    months: i64,
    adjusted_count: i64,
    adjusted_total: i64,
    not_paid_count: i64,
}

#[derive(Serialize, Debug)]
pub struct YearStat {
    year: i32,
    /// Months with rows (ahead months not counted).
    months: i64,
    income: i64,
    out: i64,
    paid: i64,
    adjusted: i64,
    not_paid: i64,
    by_group: BTreeMap<String, i64>,
}

#[derive(Serialize, Deserialize, FromRow, Default, Debug)]
pub struct Reflection {
    went_well: Option<String>,
    surprised: Option<String>,
    next_time: Option<String>,
    #[serde(default)]
    updated_at: Option<i64>,
}

#[derive(Serialize)]
pub struct Overview {
    year: i32,
    today: Month,
    cushion_pct: u32,
    /// How many months of the year count for "so far" and for comparing with
    /// last year's same months: 12 for a past year, today's month for this
    /// year, 0 for a year still ahead.
    upto: u32,
    /// The first month with any rows, ever.
    first_month: Option<Month>,
    months: Vec<MonthStat>,
    prev_months: Vec<MonthStat>,
    rows: Vec<RowStat>,
    /// Oldest first, ending with `year`.
    years: Vec<YearStat>,
    reflection: Reflection,
    /// What was written for the year before, to look back on.
    prev_reflection: Reflection,
}

#[derive(FromRow)]
struct Line {
    month: String,
    group_id: String,
    name: String,
    status: String,
    amount: i64,
}

fn check_year(year: i32) -> AppResult<i32> {
    (2000..=2100)
        .contains(&year)
        .then_some(year)
        .ok_or_else(|| AppError::bad("pick a year between 2000 and 2100"))
}

fn kind_of(month: Month, today: Month) -> Kind {
    match month.cmp(&today) {
        std::cmp::Ordering::Less => Kind::Past,
        std::cmp::Ordering::Equal => Kind::Current,
        std::cmp::Ordering::Greater => Kind::Ahead,
    }
}

/// Sums the rows of one month.
fn month_stat(
    month: Month,
    today: Month,
    income: i64,
    lines: &[&Line],
    spent: i64,
    cushion_pct: u32,
) -> MonthStat {
    let mut st = MonthStat {
        month,
        kind: kind_of(month, today),
        has_data: !lines.is_empty() || spent > 0,
        income,
        out: 0,
        paid: 0,
        adjusted: 0,
        not_paid: 0,
        by_group: BTreeMap::new(),
        verdict: None,
    };
    for l in lines {
        match l.status.as_str() {
            "adjusted" => st.adjusted += l.amount,
            s => {
                st.out += l.amount;
                *st.by_group.entry(l.group_id.clone()).or_default() += l.amount;
                if s == "paid" {
                    st.paid += l.amount;
                } else if s == "not_paid" {
                    st.not_paid += l.amount;
                }
            }
        }
    }
    // Day-to-day spending: already paid, shown as its own line.
    if spent > 0 {
        st.out += spent;
        st.paid += spent;
        st.by_group.insert("spending".into(), spent);
    }
    if st.has_data {
        st.verdict = Some(verdict(income, st.out, cushion_pct));
    }
    st
}

pub async fn overview(
    State(state): State<AppState>,
    _user: CurrentUser,
    Query(q): Query<OverviewQuery>,
) -> AppResult<Json<Overview>> {
    let today = this_month();
    let year = check_year(q.year.unwrap_or(today.year()))?;
    if year > today.year() + 1 {
        return Err(AppError::bad("that year is too far ahead"));
    }
    let settings = load_settings(&state).await?;

    // The rest of this year is planned like the Ahead page does it, so the
    // year can be drawn whole. Past months are never filled in.
    if year >= today.year() {
        let mut m = if year == today.year() {
            today
        } else {
            Month::new(year, 1).expect("valid month")
        };
        while m.year() == year {
            materialize(&state, m).await?;
            m = m.next();
        }
    }

    let first = Month::new(year - YEARS_BACK + 1, 1).expect("valid month");
    let last = Month::new(year, 12).expect("valid month");
    let lines: Vec<Line> = sqlx::query_as(
        "SELECT month, group_id, name, status, amount FROM items WHERE removed = 0 AND month BETWEEN ? AND ? ORDER BY month",
    )
    .bind(first.to_string())
    .bind(last.to_string())
    .fetch_all(&state.db)
    .await?;
    let mut by_month: HashMap<&str, Vec<&Line>> = HashMap::new();
    for l in &lines {
        by_month.entry(l.month.as_str()).or_default().push(l);
    }

    let upto: u32 = match year.cmp(&today.year()) {
        std::cmp::Ordering::Less => 12,
        std::cmp::Ordering::Equal => today.month(),
        std::cmp::Ordering::Greater => 0,
    };

    // Every month of the five years, in order.
    let mut stats: Vec<MonthStat> = Vec::with_capacity((YEARS_BACK * 12) as usize);
    let mut m = first;
    while m <= last {
        let key = m.to_string();
        let rows = by_month.get(key.as_str()).map(Vec::as_slice).unwrap_or(&[]);
        let spent = crate::routes::daily::spent_in(&state, m).await?;
        let income = if rows.is_empty() && spent == 0 {
            0
        } else {
            income_total(&state, m, settings.income).await?
        };
        stats.push(month_stat(
            m,
            today,
            income,
            rows,
            spent,
            settings.cushion_pct,
        ));
        m = m.next();
    }

    let years = (0..YEARS_BACK)
        .map(|i| {
            let y = first.year() + i;
            let mut ys = YearStat {
                year: y,
                months: 0,
                income: 0,
                out: 0,
                paid: 0,
                adjusted: 0,
                not_paid: 0,
                by_group: BTreeMap::new(),
            };
            for s in stats
                .iter()
                .filter(|s| s.month.year() == y && s.has_data && s.kind != Kind::Ahead)
            {
                ys.months += 1;
                ys.income += s.income;
                ys.out += s.out;
                ys.paid += s.paid;
                ys.adjusted += s.adjusted;
                ys.not_paid += s.not_paid;
                for (g, a) in &s.by_group {
                    *ys.by_group.entry(g.clone()).or_default() += a;
                }
            }
            ys
        })
        .collect();

    // Per payment (by name), this year's counted months against the same
    // months last year.
    let mut rows: BTreeMap<(String, String), RowStat> = BTreeMap::new();
    for l in &lines {
        let Ok(lm) = l.month.parse::<Month>() else {
            continue;
        };
        if lm.month() > upto || (lm.year() != year && lm.year() != year - 1) {
            continue;
        }
        let r = rows
            .entry((l.name.clone(), l.group_id.clone()))
            .or_insert_with(|| RowStat {
                name: l.name.clone(),
                group_id: l.group_id.clone(),
                total: 0,
                prev_total: 0,
                months: 0,
                adjusted_count: 0,
                adjusted_total: 0,
                not_paid_count: 0,
            });
        let counted = l.status != "adjusted";
        if lm.year() == year - 1 {
            if counted {
                r.prev_total += l.amount;
            }
            continue;
        }
        r.months += 1;
        if counted {
            r.total += l.amount;
        } else {
            r.adjusted_count += 1;
            r.adjusted_total += l.amount;
        }
        if l.status == "not_paid" {
            r.not_paid_count += 1;
        }
    }
    let mut rows: Vec<RowStat> = rows
        .into_values()
        .filter(|r| r.months > 0 || r.prev_total > 0)
        .collect();
    rows.sort_by(|a, b| b.total.cmp(&a.total).then(b.prev_total.cmp(&a.prev_total)));

    let mut months: Vec<MonthStat> = Vec::new();
    let mut prev_months: Vec<MonthStat> = Vec::new();
    for s in stats {
        if s.month.year() == year {
            months.push(s);
        } else if s.month.year() == year - 1 {
            prev_months.push(s);
        }
    }

    let first_month: Option<String> =
        sqlx::query_scalar("SELECT min(month) FROM items WHERE removed = 0")
            .fetch_one(&state.db)
            .await?;
    Ok(Json(Overview {
        year,
        today,
        cushion_pct: settings.cushion_pct,
        upto,
        first_month: first_month.and_then(|m| m.parse().ok()),
        months,
        prev_months,
        rows,
        years,
        reflection: reflection_of(&state, year).await?,
        prev_reflection: reflection_of(&state, year - 1).await?,
    }))
}

async fn reflection_of(state: &AppState, year: i32) -> AppResult<Reflection> {
    Ok(sqlx::query_as(
        "SELECT went_well, surprised, next_time, updated_at FROM reflections WHERE year = ?",
    )
    .bind(year)
    .fetch_optional(&state.db)
    .await?
    .unwrap_or_default())
}

#[derive(Deserialize)]
pub struct ReflectionInput {
    went_well: Option<String>,
    surprised: Option<String>,
    next_time: Option<String>,
}

/// Saves the notes for a year. Empty answers are cleared.
pub async fn save_reflection(
    State(state): State<AppState>,
    _user: CurrentUser,
    Path(year): Path<i32>,
    Json(req): Json<ReflectionInput>,
) -> AppResult<Json<Reflection>> {
    let year = check_year(year)?;
    let clean = |s: Option<String>| clean_note(s.as_deref(), 2000);
    let (went_well, surprised, next_time) = (
        clean(req.went_well)?,
        clean(req.surprised)?,
        clean(req.next_time)?,
    );
    sqlx::query(
        "INSERT INTO reflections (year, went_well, surprised, next_time, updated_at) VALUES (?, ?, ?, ?, ?)
         ON CONFLICT (year) DO UPDATE SET went_well = excluded.went_well, surprised = excluded.surprised,
             next_time = excluded.next_time, updated_at = excluded.updated_at",
    )
    .bind(year)
    .bind(went_well)
    .bind(surprised)
    .bind(next_time)
    .bind(now_ms())
    .execute(&state.db)
    .await?;
    reflection_of(&state, year).await.map(Json)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::routes::months::income_of;
    use crate::routes::months::tests::state;

    fn user() -> CurrentUser {
        CurrentUser {
            id: "u".into(),
            username: "asha".into(),
            display_name: "Asha".into(),
            locale: "en".into(),
            theme: "system".into(),
            session_id: String::new(),
        }
    }

    async fn add(
        state: &AppState,
        month: &str,
        group: &str,
        name: &str,
        amount: i64,
        status: &str,
    ) {
        sqlx::query(
            "INSERT INTO items (id, month, group_id, name, amount, due_day, status, touched, created_at, updated_at)
             VALUES (?, ?, ?, ?, ?, 1, ?, 1, 0, 0)",
        )
        .bind(crate::db::new_id())
        .bind(month)
        .bind(group)
        .bind(name)
        .bind(amount)
        .bind(status)
        .execute(&state.db)
        .await
        .unwrap();
    }

    #[tokio::test]
    async fn past_years_add_up_and_gaps_stay_gaps() {
        let (state, _dir) = state().await;
        sqlx::query("INSERT INTO settings (key, value) VALUES ('income', '100000') ON CONFLICT (key) DO UPDATE SET value = excluded.value")
            .execute(&state.db)
            .await
            .unwrap();
        add(&state, "2021-03", "cards", "Card", 40000, "paid").await;
        add(&state, "2021-03", "savings", "SIP", 10000, "adjusted").await;
        add(&state, "2021-04", "cards", "Card", 50000, "not_paid").await;
        add(&state, "2020-03", "cards", "Card", 30000, "paid").await;

        let me = user();
        let Json(ov) = overview(
            State(state.clone()),
            me,
            Query(OverviewQuery { year: Some(2021) }),
        )
        .await
        .unwrap();
        assert_eq!(ov.upto, 12);
        assert_eq!(ov.months.len(), 12);
        assert_eq!(ov.prev_months.len(), 12);
        let mar = &ov.months[2];
        assert!(mar.has_data);
        assert_eq!(
            (mar.out, mar.paid, mar.adjusted, mar.income),
            (40000, 40000, 10000, 100000)
        );
        assert_eq!(mar.by_group.get("cards"), Some(&40000));
        assert!(!ov.months[0].has_data, "January was never opened");
        assert_eq!(ov.months[0].income, 0, "and gets no made-up income");

        let y21 = ov.years.last().unwrap();
        assert_eq!(
            (y21.year, y21.months, y21.out, y21.not_paid, y21.income),
            (2021, 2, 90000, 50000, 200000)
        );
        assert_eq!(ov.years.len(), 5);
        assert_eq!(ov.years[0].year, 2017);

        let card = ov.rows.iter().find(|r| r.name == "Card").unwrap();
        assert_eq!(
            (
                card.total,
                card.prev_total,
                card.months,
                card.not_paid_count
            ),
            (90000, 30000, 2, 1)
        );
        let sip = ov.rows.iter().find(|r| r.name == "SIP").unwrap();
        assert_eq!(
            (sip.total, sip.adjusted_count, sip.adjusted_total),
            (0, 1, 10000)
        );
        assert_eq!(
            ov.first_month.map(|m| m.to_string()).as_deref(),
            Some("2020-03")
        );
    }

    #[tokio::test]
    async fn income_history_keeps_old_months_old() {
        let (state, _dir) = state().await;
        sqlx::query(
            "INSERT INTO income_history (month, amount) VALUES ('0000-01', 100), ('2022-06', 200)",
        )
        .execute(&state.db)
        .await
        .unwrap();
        let m = |s: &str| s.parse::<Month>().unwrap();
        assert_eq!(
            income_of(&state, m("2022-05"), 999).await.unwrap(),
            (100, false)
        );
        assert_eq!(
            income_of(&state, m("2022-06"), 999).await.unwrap(),
            (200, false)
        );
        assert_eq!(
            income_of(&state, m("2030-01"), 999).await.unwrap(),
            (200, false)
        );
    }

    #[tokio::test]
    async fn reflections_are_saved_and_cleaned() {
        let (state, _dir) = state().await;
        let me = user();
        let input = ReflectionInput {
            went_well: Some("  Paid every card on time  ".into()),
            surprised: Some("".into()),
            next_time: None,
        };
        let Json(r) = save_reflection(State(state.clone()), me, Path(2025), Json(input))
            .await
            .unwrap();
        assert_eq!(r.went_well.as_deref(), Some("Paid every card on time"));
        assert_eq!(r.surprised, None);
        assert!(r.updated_at.is_some());
        let bad = ReflectionInput {
            went_well: Some("x".repeat(2001)),
            surprised: None,
            next_time: None,
        };
        assert!(
            save_reflection(State(state), user(), Path(2025), Json(bad))
                .await
                .is_err()
        );
    }
}
