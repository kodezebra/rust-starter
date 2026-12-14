//! EXAMPLE routes — thin handlers: extract, call the service, reply.

use crate::api::AppState;
use crate::domain::notes::{Note, NoteInput};
use crate::error::Result;
use axum::extract::{Path, Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::routing::get;
use axum::{Json, Router};
use lan_net::server::AuthedDevice;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Deserialize)]
pub struct ListQuery {
    pub q: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct DeleteResponse {
    pub deleted: bool,
}

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/v1/notes", get(list).post(create))
        .route(
            "/api/v1/notes/{id}",
            get(get_one).put(update).delete(delete),
        )
}

fn idempotency_key(headers: &HeaderMap) -> Option<String> {
    headers
        .get("idempotency-key")
        .and_then(|v| v.to_str().ok())
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty())
}

async fn list(
    State(state): State<AppState>,
    _device: AuthedDevice,
    Query(query): Query<ListQuery>,
) -> Result<Json<Vec<Note>>> {
    let notes = state.service.list(query.q.as_deref())?;
    Ok(Json(notes))
}

async fn create(
    State(state): State<AppState>,
    _device: AuthedDevice,
    headers: HeaderMap,
    Json(input): Json<NoteInput>,
) -> Result<(StatusCode, Json<Note>)> {
    let key = idempotency_key(&headers);
    let note = state.service.create(input, key.as_deref())?;
    Ok((StatusCode::CREATED, Json(note)))
}

async fn get_one(
    State(state): State<AppState>,
    _device: AuthedDevice,
    Path(id): Path<Uuid>,
) -> Result<Json<Note>> {
    Ok(Json(state.service.get(id)?))
}

async fn update(
    State(state): State<AppState>,
    _device: AuthedDevice,
    Path(id): Path<Uuid>,
    Json(input): Json<NoteInput>,
) -> Result<Json<Note>> {
    Ok(Json(state.service.update(id, input)?))
}

async fn delete(
    State(state): State<AppState>,
    _device: AuthedDevice,
    Path(id): Path<Uuid>,
) -> Result<Json<DeleteResponse>> {
    state.service.delete(id)?;
    Ok(Json(DeleteResponse { deleted: true }))
}
