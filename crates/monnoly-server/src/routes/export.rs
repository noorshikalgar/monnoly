//! CSV export of months' rows, for a spreadsheet.

use axum::extract::{Query, State};
use axum::http::header;
use axum::response::{IntoResponse, Response};
use monnoly_core::money::format_indian;
use serde::Deserialize;

use crate::auth::CurrentUser;
use crate::error::{AppError, AppResult};
use crate::routes::months::parse_month;
use crate::state::AppState;

/// month, group, name, amount, due day, status, note
type Row = (String, String, String, i64, i64, String, Option<String>);

#[derive(Deserialize)]
pub struct Range {
    from: String,
    to: String,
}

/// A CSV field: quoted when needed, and never read as a formula by a
/// spreadsheet (a leading = + - @ gets a quote mark).
fn field(s: &str) -> String {
    let s = if s.starts_with(['=', '+', '-', '@', '\t', '\r']) {
        format!("'{s}")
    } else {
        s.to_string()
    };
    if s.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s
    }
}

pub async fn items_csv(
    State(state): State<AppState>,
    _user: CurrentUser,
    Query(r): Query<Range>,
) -> AppResult<Response> {
    let (from, to) = (parse_month(&r.from)?, parse_month(&r.to)?);
    if to < from || from.months_until(to) > 120 {
        return Err(AppError::bad("pick at most ten years, oldest month first"));
    }
    let rows: Vec<Row> = sqlx::query_as(
        "SELECT i.month, g.name, i.name, i.amount, i.due_day, i.status, i.note FROM items i JOIN groups g ON g.id = i.group_id
         WHERE i.month BETWEEN ? AND ? AND i.removed = 0 ORDER BY i.month, g.position, i.due_day, i.name",
    )
    .bind(from.to_string())
    .bind(to.to_string())
    .fetch_all(&state.db)
    .await?;
    let mut csv = String::from("\u{feff}month,group,name,amount,due_day,status,note\n");
    for (month, group, name, amount, day, status, note) in rows {
        let amount = format_indian(amount).replace(',', "");
        csv.push_str(&format!(
            "{},{},{},{},{},{},{}\n",
            month,
            field(&group),
            field(&name),
            amount,
            day,
            status,
            field(note.as_deref().unwrap_or(""))
        ));
    }
    Ok((
        [
            (header::CONTENT_TYPE, "text/csv; charset=utf-8".to_owned()),
            (
                header::CONTENT_DISPOSITION,
                format!("attachment; filename=\"monnoly-{from}-to-{to}.csv\""),
            ),
            (header::CACHE_CONTROL, "no-store".to_owned()),
        ],
        csv,
    )
        .into_response())
}

#[cfg(test)]
mod tests {
    use super::field;

    #[test]
    fn fields_are_safe() {
        assert_eq!(field("Home"), "Home");
        assert_eq!(field("a,b"), "\"a,b\"");
        assert_eq!(field("=HYPERLINK()"), "'=HYPERLINK()");
        assert_eq!(field("say \"hi\""), "\"say \"\"hi\"\"\"");
        assert_eq!(field("x\ny"), "\"x\ny\"");
    }
}
