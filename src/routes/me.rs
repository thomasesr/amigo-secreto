use axum::extract::State;
use axum::Json;
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::auth::CurrentUser;
use crate::error::{AppError, AppResult};
use crate::state::AppState;

#[derive(Serialize)]
pub struct MeResponse {
    pub id: i64,
    pub name: String,
    pub is_organizer: bool,
    pub wish: String,
    pub ready: bool,
    pub viewed: bool,
    pub drawn: bool,
    pub participants: i64,
    pub ready_count: i64,
}

#[derive(Serialize)]
pub struct AssignmentResponse {
    pub receiver_name: String,
    pub receiver_wish: String,
}

#[derive(Deserialize)]
pub struct WishBody {
    pub wish: String,
}

#[derive(Deserialize)]
pub struct ReadyBody {
    pub ready: bool,
}

async fn drawn_at(state: &AppState) -> AppResult<Option<String>> {
    let (drawn,): (Option<String>,) = sqlx::query_as("SELECT drawn_at FROM event WHERE id = 1")
        .fetch_one(&state.pool)
        .await?;
    Ok(drawn)
}

pub async fn me(State(state): State<AppState>, user: CurrentUser) -> AppResult<Json<MeResponse>> {
    let (wish, ready, viewed): (String, i64, Option<String>) =
        sqlx::query_as("SELECT wish, ready, viewed_at FROM users WHERE id = ?1")
            .bind(user.id)
            .fetch_one(&state.pool)
            .await?;

    let (participants, ready_count): (i64, i64) =
        sqlx::query_as("SELECT COUNT(*), COALESCE(SUM(ready), 0) FROM users")
            .fetch_one(&state.pool)
            .await?;

    Ok(Json(MeResponse {
        id: user.id,
        name: user.name,
        is_organizer: user.is_organizer,
        wish,
        ready: ready != 0,
        viewed: viewed.is_some(),
        drawn: drawn_at(&state).await?.is_some(),
        participants,
        ready_count,
    }))
}

/// Wishes stay editable until the draw, then freeze so the giver sees a
/// stable list.
pub async fn set_wish(
    State(state): State<AppState>,
    user: CurrentUser,
    Json(body): Json<WishBody>,
) -> AppResult<Json<serde_json::Value>> {
    if drawn_at(&state).await?.is_some() {
        return Err(AppError::conflict("o sorteio já foi feito"));
    }
    let wish = body.wish.trim();
    if wish.chars().count() > 2000 {
        return Err(AppError::bad_request("o desejo é muito longo (máximo de 2000 caracteres)"));
    }
    sqlx::query("UPDATE users SET wish = ?1 WHERE id = ?2")
        .bind(wish)
        .bind(user.id)
        .execute(&state.pool)
        .await?;
    Ok(Json(json!({ "ok": true, "wish": wish })))
}

pub async fn set_ready(
    State(state): State<AppState>,
    user: CurrentUser,
    Json(body): Json<ReadyBody>,
) -> AppResult<Json<serde_json::Value>> {
    if drawn_at(&state).await?.is_some() {
        return Err(AppError::conflict("o sorteio já foi feito"));
    }
    if body.ready {
        let (wish,): (String,) = sqlx::query_as("SELECT wish FROM users WHERE id = ?1")
            .bind(user.id)
            .fetch_one(&state.pool)
            .await?;
        if wish.trim().is_empty() {
            return Err(AppError::bad_request("escreva seu desejo antes de marcar que está pronto"));
        }
    }
    sqlx::query("UPDATE users SET ready = ?1 WHERE id = ?2")
        .bind(i64::from(body.ready))
        .bind(user.id)
        .execute(&state.pool)
        .await?;
    Ok(Json(json!({ "ok": true, "ready": body.ready })))
}

/// Reading the assignment is what marks the participant as "viewed" for the
/// organizer's status board. Only the first read stamps the time.
pub async fn assignment(
    State(state): State<AppState>,
    user: CurrentUser,
) -> AppResult<Json<AssignmentResponse>> {
    if drawn_at(&state).await?.is_none() {
        return Err(AppError::conflict("o sorteio ainda não foi feito"));
    }

    let row: Option<(String, String)> = sqlx::query_as(
        "SELECT u.name, u.wish
         FROM assignments a JOIN users u ON u.id = a.receiver_id
         WHERE a.giver_id = ?1",
    )
    .bind(user.id)
    .fetch_optional(&state.pool)
    .await?;

    let (receiver_name, receiver_wish) =
        row.ok_or_else(|| AppError::not_found("nenhum sorteio encontrado para esta conta"))?;

    sqlx::query("UPDATE users SET viewed_at = datetime('now') WHERE id = ?1 AND viewed_at IS NULL")
        .bind(user.id)
        .execute(&state.pool)
        .await?;

    Ok(Json(AssignmentResponse { receiver_name, receiver_wish }))
}
