use salvo::oapi::ToSchema;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct TaskInfoResponse {
    pub name: String,
    pub description: String,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct RunTaskRequest {
    /// Registered task name (colon or underscore form, e.g. `compliance:analyze-pipeline`).
    pub name: String,
    /// Optional CLI-style task arguments (e.g. `["--academic-year=2023", "--skip-rag"]`).
    pub args: Option<Vec<String>>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct RunTaskResponse {
    pub job_id: Uuid,
    pub task_name: String,
    pub status: String,
    /// Subscribe on WebSocket `/api/v1/realtime/ws` to this channel (or `tasks:all`).
    pub channel: String,
    pub websocket_url: String,
}
