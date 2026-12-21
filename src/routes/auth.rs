use axum::extract::State;
use axum::http::{HeaderMap, header};
use axum::Json;
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::auth::{
    clear_cookie, create_session, destroy_session, hash_password, session_cookie, verify_password,
    CurrentUser,
};
use crate::error::{AppError, AppResult};
use crate::state::AppState;

#[derive(Deserialize)]
pub struct Credentials {
    pub name: String,
    pub password: String,
}

#[derive(Serialize)]
pub struct Identity {
    pub id: i64,
    pub name: String,
    pub is_organizer: bool,
}

fn validate(creds: &Credentials) -> AppResult<(String, String)> {
    let name = creds.name.trim().to_string();
    if name.is_empty() || name.chars().count() > 40 {
        return Err(AppError::bad_request("o nome precisa ter de 1 a 40 caracteres"));
    }
    if creds.password.chars().count() < 6 {
        return Err(AppError::bad_request("a senha precisa ter pelo menos 6 caracteres"));
    }
    Ok((name, creds.password.clone()))
}

fn with_cookie(token: &str, secure: bool, body: Identity) -> (HeaderMap, Json<Identity>) {
    let mut headers = HeaderMap::new();
    headers.insert(
        header::SET_COOKIE,
        session_cookie(token, secure).parse().expect("valid cookie"),
    );
    (headers, Json(body))
}

/// The first account created owns the event; everyone after is a participant.
pub async fn register(
    State(state): State<AppState>,
    Json(creds): Json<Credentials>,
) -> AppResult<(HeaderMap, Json<Identity>)> {
    let (name, password) = validate(&creds)?;

    let (drawn_at, registration_open): (Option<String>, i64) =
        sqlx::query_as("SELECT drawn_at, registration_open FROM event WHERE id = 1")
            .fetch_one(&state.pool)
            .await?;
    if drawn_at.is_some() {
        return Err(AppError::conflict("o sorteio já foi feito"));
    }
    if registration_open == 0 {
        return Err(AppError::forbidden("as inscrições estão fechadas"));
    }

    let hash = hash_password(&password)?;

    // `is_organizer` is decided inside the INSERT itself: SQLite serialises
    // writers, so two people registering at the same instant cannot both read
    // an empty table and both come out as organizer. The partial unique index
    // on `is_organizer = 1` is the second lock on that door.
    let inserted: Result<(i64, i64), sqlx::Error> = sqlx::query_as(
        "INSERT INTO users (name, password_hash, is_organizer)
         VALUES (?1, ?2, (SELECT COUNT(*) = 0 FROM users))
         RETURNING id, is_organizer",
    )
    .bind(&name)
    .bind(&hash)
    .fetch_one(&state.pool)
    .await;

    let (id, is_organizer) = match inserted {
        Ok((id, flag)) => (id, flag != 0),
        Err(sqlx::Error::Database(e)) if e.is_unique_violation() => {
            return Err(AppError::conflict("esse nome já está em uso"));
        }
        Err(e) => return Err(e.into()),
    };

    let token = create_session(&state.pool, id).await?;
    Ok(with_cookie(
        &token,
        state.secure_cookies,
        Identity { id, name, is_organizer },
    ))
}

pub async fn login(
    State(state): State<AppState>,
    Json(creds): Json<Credentials>,
) -> AppResult<(HeaderMap, Json<Identity>)> {
    let name = creds.name.trim().to_string();
    let row: Option<(i64, String, String, i64)> =
        sqlx::query_as("SELECT id, name, password_hash, is_organizer FROM users WHERE name = ?1")
            .bind(&name)
            .fetch_optional(&state.pool)
            .await?;

    let Some((id, name, hash, is_organizer)) = row else {
        return Err(AppError::unauthorized("nome ou senha incorretos"));
    };
    if !verify_password(&creds.password, &hash) {
        return Err(AppError::unauthorized("nome ou senha incorretos"));
    }

    let token = create_session(&state.pool, id).await?;
    Ok(with_cookie(
        &token,
        state.secure_cookies,
        Identity { id, name, is_organizer: is_organizer != 0 },
    ))
}

pub async fn logout(
    State(state): State<AppState>,
    user: CurrentUser,
) -> AppResult<(HeaderMap, Json<serde_json::Value>)> {
    destroy_session(&state.pool, &user.token).await?;
    let mut headers = HeaderMap::new();
    headers.insert(
        header::SET_COOKIE,
        clear_cookie(state.secure_cookies).parse().expect("valid cookie"),
    );
    Ok((headers, Json(json!({ "ok": true }))))
}
