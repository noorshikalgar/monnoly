//! First-run setup, sign in and out, the profile, and settings (usual
//! income and the cushion).

use axum::Json;
use axum::extract::State;
use axum::http::HeaderMap;
use axum::http::header::USER_AGENT;
use axum_extra::extract::CookieJar;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::auth::{self, CurrentUser};
use crate::db::{new_id, now_ms};
use crate::error::{AppError, AppResult};
use crate::state::AppState;

pub const LOCALES: &[&str] = &["en", "hi", "mr"];
pub const THEMES: &[&str] = &["system", "light", "dark", "saffron"];

pub async fn health() -> Json<Value> {
    Json(json!({ "status": "ok", "version": env!("CARGO_PKG_VERSION") }))
}

async fn user_count(state: &AppState) -> AppResult<i64> {
    Ok(sqlx::query_scalar("SELECT count(*) FROM users")
        .fetch_one(&state.db)
        .await?)
}

pub async fn setup_status(State(state): State<AppState>) -> AppResult<Json<Value>> {
    let needs_setup = user_count(&state).await? == 0;
    Ok(Json(
        json!({ "needs_setup": needs_setup, "version": env!("CARGO_PKG_VERSION") }),
    ))
}

#[derive(Deserialize)]
pub struct SetupRequest {
    username: String,
    display_name: String,
    password: String,
    #[serde(default)]
    locale: Option<String>,
}

pub fn clean_locale(locale: Option<&str>) -> &'static str {
    locale
        .and_then(|l| LOCALES.iter().find(|x| **x == l).copied())
        .unwrap_or("en")
}

fn user_agent(headers: &HeaderMap) -> Option<String> {
    headers
        .get(USER_AGENT)
        .and_then(|v| v.to_str().ok())
        .map(String::from)
}

/// First-run setup: creates the one account. Only works while there is
/// none; a second attempt (even at the same moment) is refused.
pub async fn setup(
    State(state): State<AppState>,
    jar: CookieJar,
    headers: HeaderMap,
    Json(req): Json<SetupRequest>,
) -> AppResult<(CookieJar, Json<MeResponse>)> {
    let username = auth::normalize_username(&req.username)?;
    let display_name = auth::clean_display_name(&req.display_name)?;
    auth::check_password_strength(&req.password)?;
    let hash = auth::hash_password(req.password).await?;

    let id = new_id();
    let mut tx = state.db.begin().await?;
    // One statement: it inserts only while the table is empty, so two setups
    // racing each other cannot both create an account.
    let created = sqlx::query(
        "INSERT INTO users (id, username, display_name, password_hash, locale, created_at)
         SELECT ?, ?, ?, ?, ?, ? WHERE NOT EXISTS (SELECT 1 FROM users)",
    )
    .bind(&id)
    .bind(&username)
    .bind(&display_name)
    .bind(&hash)
    .bind(clean_locale(req.locale.as_deref()))
    .bind(now_ms())
    .execute(&mut *tx)
    .await?
    .rows_affected();
    if created == 0 {
        return Err(AppError::Conflict("setup is already complete".into()));
    }
    tx.commit().await?;

    let cookie = auth::start_session(&state, &id, user_agent(&headers)).await?;
    let me = me_for(&state, &id).await?;
    Ok((jar.add(cookie), Json(me)))
}

#[derive(Deserialize)]
pub struct LoginRequest {
    username: String,
    password: String,
}

pub async fn login(
    State(state): State<AppState>,
    jar: CookieJar,
    headers: HeaderMap,
    Json(req): Json<LoginRequest>,
) -> AppResult<(CookieJar, Json<MeResponse>)> {
    let username = req.username.trim().to_lowercase();
    if state.login_locked(&username) {
        return Err(AppError::TooManyRequests);
    }
    let row: Option<(String, String)> =
        sqlx::query_as("SELECT id, password_hash FROM users WHERE username = ?")
            .bind(&username)
            .fetch_optional(&state.db)
            .await?;
    // Verify even for unknown users so timing does not reveal who exists.
    let (user_id, hash) = match row {
        Some((id, hash)) => (Some(id), hash),
        None => (None, auth::DUMMY_HASH.to_string()),
    };
    let ok = auth::verify_password(req.password, hash).await?;
    match user_id {
        Some(id) if ok => {
            state.clear_login_failures(&username);
            let cookie = auth::start_session(&state, &id, user_agent(&headers)).await?;
            let me = me_for(&state, &id).await?;
            Ok((jar.add(cookie), Json(me)))
        }
        _ => {
            state.record_login_failure(&username);
            Err(AppError::bad("wrong username or password"))
        }
    }
}

pub async fn logout(
    State(state): State<AppState>,
    jar: CookieJar,
) -> AppResult<(CookieJar, Json<Value>)> {
    auth::end_session(&state, &jar).await?;
    Ok((
        jar.add(auth::clear_cookie(&state)),
        Json(json!({ "ok": true })),
    ))
}

#[derive(Serialize)]
pub struct MeResponse {
    #[serde(flatten)]
    pub user: CurrentUser,
    pub currency: String,
    /// The welcome tour has been seen (or skipped).
    pub tour_seen: bool,
}

pub async fn me_for(state: &AppState, user_id: &str) -> AppResult<MeResponse> {
    let user: CurrentUser =
        sqlx::query_as("SELECT id, username, display_name, locale, theme, '' AS session_id FROM users WHERE id = ?")
            .bind(user_id)
            .fetch_one(&state.db)
            .await?;
    let currency = setting(state, "currency")
        .await?
        .unwrap_or_else(|| "INR".into());
    let tour: Option<i64> = sqlx::query_scalar("SELECT tour_seen_at FROM users WHERE id = ?")
        .bind(user_id)
        .fetch_one(&state.db)
        .await?;
    Ok(MeResponse {
        user,
        currency,
        tour_seen: tour.is_some(),
    })
}

pub async fn setting(state: &AppState, key: &str) -> AppResult<Option<String>> {
    Ok(
        sqlx::query_scalar("SELECT value FROM settings WHERE key = ?")
            .bind(key)
            .fetch_optional(&state.db)
            .await?,
    )
}

pub async fn me(State(state): State<AppState>, user: CurrentUser) -> AppResult<Json<MeResponse>> {
    Ok(Json(me_for(&state, &user.id).await?))
}

#[derive(Deserialize)]
pub struct UpdateMe {
    display_name: Option<String>,
    locale: Option<String>,
    theme: Option<String>,
    /// true: the tour is done; false: show it again.
    tour_seen: Option<bool>,
}

pub async fn update_me(
    State(state): State<AppState>,
    user: CurrentUser,
    Json(req): Json<UpdateMe>,
) -> AppResult<Json<MeResponse>> {
    if let Some(locale) = &req.locale {
        if !LOCALES.contains(&locale.as_str()) {
            return Err(AppError::bad("unsupported language"));
        }
    }
    if let Some(theme) = &req.theme {
        if !THEMES.contains(&theme.as_str()) {
            return Err(AppError::bad("unknown theme"));
        }
    }
    let name = req
        .display_name
        .as_deref()
        .map(auth::clean_display_name)
        .transpose()?;
    sqlx::query(
        "UPDATE users SET display_name = coalesce(?, display_name), locale = coalesce(?, locale),
             theme = coalesce(?, theme) WHERE id = ?",
    )
    .bind(name)
    .bind(req.locale)
    .bind(req.theme)
    .bind(&user.id)
    .execute(&state.db)
    .await?;
    let now = crate::db::now_ms();
    if let Some(seen) = req.tour_seen {
        sqlx::query("UPDATE users SET tour_seen_at = ? WHERE id = ?")
            .bind(seen.then_some(now))
            .bind(&user.id)
            .execute(&state.db)
            .await?;
    }
    Ok(Json(me_for(&state, &user.id).await?))
}

#[derive(Deserialize)]
pub struct ChangePassword {
    current: String,
    new: String,
}

/// Changes the password and signs out every other device.
pub async fn change_password(
    State(state): State<AppState>,
    user: CurrentUser,
    Json(req): Json<ChangePassword>,
) -> AppResult<Json<Value>> {
    auth::check_password_strength(&req.new)?;
    if state.login_locked(&user.username) {
        return Err(AppError::TooManyRequests);
    }
    let hash: String = sqlx::query_scalar("SELECT password_hash FROM users WHERE id = ?")
        .bind(&user.id)
        .fetch_one(&state.db)
        .await?;
    if !auth::verify_password(req.current, hash).await? {
        state.record_login_failure(&user.username);
        return Err(AppError::bad("current password is wrong"));
    }
    let new_hash = auth::hash_password(req.new).await?;
    let mut tx = state.db.begin().await?;
    sqlx::query("UPDATE users SET password_hash = ? WHERE id = ?")
        .bind(new_hash)
        .bind(&user.id)
        .execute(&mut *tx)
        .await?;
    sqlx::query("DELETE FROM sessions WHERE user_id = ? AND id <> ?")
        .bind(&user.id)
        .bind(&user.session_id)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(Json(json!({ "ok": true })))
}

#[derive(Serialize)]
pub struct Settings {
    /// Usual monthly income, in paise.
    pub income: i64,
    /// Share of income (percent) to keep left over for a month to be comfortable.
    pub cushion_pct: u32,
}

pub async fn load_settings(state: &AppState) -> AppResult<Settings> {
    let income = setting(state, "income")
        .await?
        .and_then(|v| v.parse().ok())
        .unwrap_or(0);
    let cushion_pct = setting(state, "cushion_pct")
        .await?
        .and_then(|v| v.parse().ok())
        .unwrap_or(10);
    Ok(Settings {
        income,
        cushion_pct,
    })
}

pub async fn get_settings(
    State(state): State<AppState>,
    _user: CurrentUser,
) -> AppResult<Json<Settings>> {
    Ok(Json(load_settings(&state).await?))
}

#[derive(Deserialize)]
pub struct UpdateSettings {
    income: Option<i64>,
    cushion_pct: Option<u32>,
}

pub async fn update_settings(
    State(state): State<AppState>,
    _user: CurrentUser,
    Json(req): Json<UpdateSettings>,
) -> AppResult<Json<Settings>> {
    let mut pairs: Vec<(&str, String)> = Vec::new();
    if let Some(income) = req.income {
        monnoly_core::check_amount_or_zero(income).map_err(AppError::bad)?;
        let before = load_settings(&state).await?.income;
        let has_history: Option<i64> = sqlx::query_scalar("SELECT 1 FROM income_history LIMIT 1")
            .fetch_optional(&state.db)
            .await?;
        // Typing the income for the first time (it was 0) is not a change:
        // it is the usual income for every month until it changes.
        if income != before && (before > 0 || has_history.is_some()) {
            // A new usual income applies from this month on; earlier months
            // keep the one they had (the first change remembers the old one).
            let mut tx = state.db.begin().await?;
            sqlx::query(
                "INSERT OR IGNORE INTO income_history (month, amount) VALUES ('0000-01', ?)",
            )
            .bind(before)
            .execute(&mut *tx)
            .await?;
            sqlx::query("INSERT INTO income_history (month, amount) VALUES (?, ?) ON CONFLICT (month) DO UPDATE SET amount = excluded.amount")
                .bind(crate::routes::months::this_month().to_string())
                .bind(income)
                .execute(&mut *tx)
                .await?;
            tx.commit().await?;
        }
        pairs.push(("income", income.to_string()));
    }
    if let Some(pct) = req.cushion_pct {
        if pct > 90 {
            return Err(AppError::bad(
                "the cushion must be between 0 and 90 percent",
            ));
        }
        pairs.push(("cushion_pct", pct.to_string()));
    }
    for (key, value) in pairs {
        sqlx::query("INSERT INTO settings (key, value) VALUES (?, ?) ON CONFLICT (key) DO UPDATE SET value = excluded.value")
            .bind(key)
            .bind(value)
            .execute(&state.db)
            .await?;
    }
    Ok(Json(load_settings(&state).await?))
}
