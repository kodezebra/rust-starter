//! One notes API for the UI, two transports: in-process service on
//! the host, HTTP via `lan-net` on a client. Screens never care which.

use app_core::api::notes::DeleteResponse;
use app_core::domain::notes::{Note, NoteInput};
use app_core::services::notes_service::NotesService;
use lan_net::LanClient;
use tokio::runtime::Runtime;
use uuid::Uuid;

#[derive(Clone)]
pub enum NotesAdapter {
    Local(NotesService),
    Remote(LanClient),
}

impl NotesAdapter {
    pub fn list(&self, rt: &Runtime, search: Option<&str>) -> Result<Vec<Note>, String> {
        match self {
            Self::Local(service) => service.list(search).map_err(|e| e.to_string()),
            Self::Remote(client) => {
                let query: Vec<(&str, &str)> = match search.filter(|q| !q.trim().is_empty()) {
                    Some(q) => vec![("q", q)],
                    None => vec![],
                };
                rt.block_on(client.get_json_query("/api/v1/notes", &query))
                    .map_err(|e| e.to_string())
            }
        }
    }

    pub fn create(
        &self,
        rt: &Runtime,
        input: NoteInput,
        idempotency_key: &str,
    ) -> Result<Note, String> {
        match self {
            Self::Local(service) => service
                .create(input, Some(idempotency_key))
                .map_err(|e| e.to_string()),
            Self::Remote(client) => rt
                .block_on(client.post_json("/api/v1/notes", &input, Some(idempotency_key)))
                .map_err(|e| e.to_string()),
        }
    }

    pub fn update(&self, rt: &Runtime, id: Uuid, input: NoteInput) -> Result<Note, String> {
        match self {
            Self::Local(service) => service.update(id, input).map_err(|e| e.to_string()),
            Self::Remote(client) => rt
                .block_on(client.put_json(&format!("/api/v1/notes/{id}"), &input))
                .map_err(|e| e.to_string()),
        }
    }

    pub fn delete(&self, rt: &Runtime, id: Uuid) -> Result<(), String> {
        match self {
            Self::Local(service) => service.delete(id).map_err(|e| e.to_string()),
            Self::Remote(client) => rt
                .block_on(client.delete_json::<DeleteResponse>(&format!("/api/v1/notes/{id}")))
                .map(|_| ())
                .map_err(|e| e.to_string()),
        }
    }
}
