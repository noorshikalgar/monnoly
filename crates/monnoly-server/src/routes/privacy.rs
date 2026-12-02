//! The privacy lock: a short PIN that shows amounts again after they were
//! hidden (for looking at Monnoly in public). Hiding needs nothing; showing
//! needs the PIN. Setting or removing the PIN needs the account password,
//! so someone holding the unlocked phone cannot change it.
//!
//! This guards against people looking over a shoulder, not against someone
//! with the account: the amounts still come from the API as usual.

use axum::Json;
use axum::extract::State;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::auth::{self, CurrentUser};
use crate::error::{AppError, AppResult};
use crate::routes::account::setting;
use crate::state::AppState;

const PIN_KEY: &str = "pin_hash";

fn check_pin(pin: &str) -> AppResult<()> {
    let ok = (4..=6).contains(&pin.len()) && pin.chars().all(|c| c.is_ascii_digit());
    ok.then_some(())
        .ok_or_else(|| AppError::bad("the PIN must be 4 to 6 digits"))
}

async fn check_password(state: &AppState, user: &CurrentUser, password: String) -> AppResult<()> {
    if state.login_locked(&user.username) {
        return Err(AppError::TooManyRequests);
    }
    let hash: String = sqlx::query_scalar("SELECT password_hash FROM users WHERE id = ?")
        .bind(&user.id)
        .fetch_one(&state.db)
        .await?;
    if !auth::verify_password(password, hash).await? {
        state.record_login_failure(&user.username);
        return Err(AppError::bad("the password is wrong"));
    }
    Ok(())
}

pub async fn status(State(state): State<AppState>, _user: CurrentUser) -> AppResult<Json<Value>> {
    Ok(Json(
        json!({ "has_pin": setting(&state, PIN_KEY).await?.is_some() }),
    ))
}

#[derive(Deserialize)]
pub struct SetPin {
    pin: String,
    password: String,
}

pub async fn set_pin(
    State(state): State<AppState>,
    user: CurrentUser,
    Json(req): Json<SetPin>,
) -> AppResult<Json<Value>> {
    check_pin(&req.pin)?;
    check_password(&state, &user, req.password).await?;
    let hash = auth::hash_password(req.pin).await?;
    sqlx::query("INSERT INTO settings (key, value) VALUES (?, ?) ON CONFLICT (key) DO UPDATE SET value = excluded.value")
        .bind(PIN_KEY)
        .bind(hash)
        .execute(&state.db)
        .await?;
    Ok(Json(json!({ "has_pin": true })))
}

#[derive(Deserialize)]
pub struct RemovePin {
    password: String,
}

pub async fn remove_pin(
    State(state): State<AppState>,
    user: CurrentUser,
    Json(req): Json<RemovePin>,
) -> AppResult<Json<Value>> {
    check_password(&state, &user, req.password).await?;
    sqlx::query("DELETE FROM settings WHERE key = ?")
        .bind(PIN_KEY)
        .execute(&state.db)
        .await?;
    Ok(Json(json!({ "has_pin": false })))
}

#[derive(Deserialize)]
pub struct Unlock {
    pin: String,
}

/// Checks the PIN. Wrong guesses lock it for a while, like sign-in.
pub async fn unlock(
    State(state): State<AppState>,
    user: CurrentUser,
    Json(req): Json<Unlock>,
) -> AppResult<Json<Value>> {
    let key = format!("pin:{}", user.id);
    if state.login_locked(&key) {
        return Err(AppError::TooManyRequests);
    }
    let Some(hash) = setting(&state, PIN_KEY).await? else {
        return Ok(Json(json!({ "ok": true })));
    };
    if auth::verify_password(req.pin, hash).await? {
        state.clear_login_failures(&key);
        Ok(Json(json!({ "ok": true })))
    } else {
        state.record_login_failure(&key);
        Err(AppError::bad("wrong PIN"))
    }
}

#[cfg(test)]
mod tests {
    use super::check_pin;

    #[test]
    fn pins() {
        assert!(check_pin("1234").is_ok());
        assert!(check_pin("123456").is_ok());
        assert!(check_pin("123").is_err());
        assert!(check_pin("1234567").is_err());
        assert!(check_pin("12a4").is_err());
        assert!(check_pin("१२३४").is_err());
    }
}
