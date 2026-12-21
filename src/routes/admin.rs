use axum::extract::{Path, State};
use axum::Json;
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::auth::Organizer;
use crate::draw::{draw_pairs, MIN_PARTICIPANTS};
use crate::error::{AppError, AppResult};
use crate::state::AppState;

#[derive(Serialize)]
pub struct Participant {
    pub id: i64,
    pub name: String,
    pub is_organizer: bool,
    pub ready: bool,
    pub has_wish: bool,
    pub viewed_at: Option<String>,
}

#[derive(Serialize)]
pub struct StatusResponse {
    pub drawn_at: Option<String>,
    pub registration_open: bool,
    pub ready_count: i64,
    pub viewed_count: i64,
    pub participants: Vec<Participant>,
}

#[derive(Deserialize)]
pub struct RegistrationBody {
    pub open: bool,
}

#[derive(Deserialize)]
pub struct ConfirmBody {
    pub confirm: bool,
}

/// Deliberately never exposes `assignments` — the organizer plays too.
pub async fn status(
    State(state): State<AppState>,
    _organizer: Organizer,
) -> AppResult<Json<StatusResponse>> {
    let (drawn_at, registration_open): (Option<String>, i64) =
        sqlx::query_as("SELECT drawn_at, registration_open FROM event WHERE id = 1")
            .fetch_one(&state.pool)
            .await?;

    let rows: Vec<(i64, String, i64, i64, String, Option<String>)> = sqlx::query_as(
        "SELECT id, name, is_organizer, ready, wish, viewed_at FROM users ORDER BY name COLLATE NOCASE",
    )
    .fetch_all(&state.pool)
    .await?;

    let participants: Vec<Participant> = rows
        .into_iter()
        .map(|(id, name, is_organizer, ready, wish, viewed_at)| Participant {
            id,
            name,
            is_organizer: is_organizer != 0,
            ready: ready != 0,
            has_wish: !wish.trim().is_empty(),
            viewed_at,
        })
        .collect();

    Ok(Json(StatusResponse {
        drawn_at,
        registration_open: registration_open != 0,
        ready_count: participants.iter().filter(|p| p.ready).count() as i64,
        viewed_count: participants.iter().filter(|p| p.viewed_at.is_some()).count() as i64,
        participants,
    }))
}

pub async fn set_registration(
    State(state): State<AppState>,
    _organizer: Organizer,
    Json(body): Json<RegistrationBody>,
) -> AppResult<Json<serde_json::Value>> {
    sqlx::query("UPDATE event SET registration_open = ?1 WHERE id = 1")
        .bind(i64::from(body.open))
        .execute(&state.pool)
        .await?;
    Ok(Json(json!({ "ok": true, "registration_open": body.open })))
}

pub async fn remove_participant(
    State(state): State<AppState>,
    organizer: Organizer,
    Path(id): Path<i64>,
) -> AppResult<Json<serde_json::Value>> {
    let (drawn_at,): (Option<String>,) = sqlx::query_as("SELECT drawn_at FROM event WHERE id = 1")
        .fetch_one(&state.pool)
        .await?;
    if drawn_at.is_some() {
        return Err(AppError::conflict("não dá para remover pessoas depois do sorteio"));
    }
    if id == organizer.0.id {
        return Err(AppError::bad_request("quem organiza não pode se remover"));
    }
    let result = sqlx::query("DELETE FROM users WHERE id = ?1")
        .bind(id)
        .execute(&state.pool)
        .await?;
    if result.rows_affected() == 0 {
        return Err(AppError::not_found("participante não encontrado"));
    }
    Ok(Json(json!({ "ok": true })))
}

/// Runs the pairing. Everyone must be marked ready; the result is written in
/// one transaction so a crash mid-draw cannot leave a half-paired event.
pub async fn draw(
    State(state): State<AppState>,
    _organizer: Organizer,
) -> AppResult<Json<serde_json::Value>> {
    let mut tx = state.pool.begin().await?;

    let (drawn_at,): (Option<String>,) = sqlx::query_as("SELECT drawn_at FROM event WHERE id = 1")
        .fetch_one(&mut *tx)
        .await?;
    if drawn_at.is_some() {
        return Err(AppError::conflict("o sorteio já foi feito"));
    }

    let rows: Vec<(i64, i64)> = sqlx::query_as("SELECT id, ready FROM users")
        .fetch_all(&mut *tx)
        .await?;
    // Checked here so the organizer gets a clear message instead of a bare
    // failure, and again inside draw_pairs, which owns the rule.
    if rows.len() < MIN_PARTICIPANTS {
        return Err(AppError::bad_request(format!(
            "é preciso ter pelo menos {MIN_PARTICIPANTS} participantes"
        )));
    }
    if rows.iter().any(|(_, ready)| *ready == 0) {
        return Err(AppError::conflict("nem todo mundo está pronto"));
    }

    let ids: Vec<i64> = rows.into_iter().map(|(id, _)| id).collect();
    let pairs = draw_pairs(&ids).ok_or_else(|| {
        AppError::bad_request(format!("é preciso ter pelo menos {MIN_PARTICIPANTS} participantes"))
    })?;

    for (giver, receiver) in &pairs {
        sqlx::query("INSERT INTO assignments (giver_id, receiver_id) VALUES (?1, ?2)")
            .bind(giver)
            .bind(receiver)
            .execute(&mut *tx)
            .await?;
    }
    sqlx::query("UPDATE event SET drawn_at = datetime('now'), registration_open = 0 WHERE id = 1")
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;

    Ok(Json(json!({ "ok": true, "pairs": pairs.len() })))
}

/// Undo the draw: clears every pairing and the "viewed" stamps so the event
/// can be run again. Requires an explicit confirm flag.
pub async fn reset(
    State(state): State<AppState>,
    _organizer: Organizer,
    Json(body): Json<ConfirmBody>,
) -> AppResult<Json<serde_json::Value>> {
    if !body.confirm {
        return Err(AppError::bad_request("envie {\"confirm\": true} para refazer o sorteio"));
    }
    let mut tx = state.pool.begin().await?;
    sqlx::query("DELETE FROM assignments").execute(&mut *tx).await?;
    sqlx::query("UPDATE users SET viewed_at = NULL").execute(&mut *tx).await?;
    sqlx::query("UPDATE event SET drawn_at = NULL, registration_open = 1 WHERE id = 1")
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(Json(json!({ "ok": true })))
}
