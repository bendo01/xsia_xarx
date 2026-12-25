use std::collections::HashMap;
use std::sync::{Arc, LazyLock, RwLock, atomic::{AtomicBool, Ordering}};

use chrono::Utc;
use salvo::oapi::ToSchema;
use serde::Serialize;
use serde_json::Value;
use uuid::Uuid;

use crate::controllers::realtime::web_socket::publish_event;

/// Maximum number of recent jobs kept in memory.
const MAX_JOBS: usize = 100;
/// Maximum number of progress events kept per job.
const MAX_EVENTS_PER_JOB: usize = 200;

/// Broadcast channel carrying live progress for every task job (admin only).
pub const ALL_TASKS_CHANNEL: &str = "tasks:all";

/// WebSocket channel carrying live progress for one specific task job (admin only).
pub fn task_channel(job_id: Uuid) -> String {
    format!("task:{job_id}")
}

/// One live progress update emitted while a task runs.
#[derive(Clone, Debug, Serialize, ToSchema)]
pub struct TaskProgressEvent {
    pub job_id: Uuid,
    pub task_name: String,
    /// `queued` | `running` | `completed` | `failed`
    pub status: String,
    pub stage: Option<String>,
    /// Completion percentage in `0..=100`, when known.
    pub progress: Option<u8>,
    pub message: String,
    pub data: Option<Value>,
    pub timestamp: String,
}

/// Summary row returned by `GET /api/v1/tasks/jobs`.
#[derive(Clone, Debug, Serialize, ToSchema)]
pub struct TaskJobSummary {
    pub id: Uuid,
    pub task_name: String,
    pub args: Vec<String>,
    pub channel: String,
    pub status: String,
    pub stage: Option<String>,
    pub progress: Option<u8>,
    pub message: String,
    pub error: Option<String>,
    pub result: Option<Value>,
    pub started_at: String,
    pub finished_at: Option<String>,
    pub created_by: Option<Uuid>,
}

/// Full job state including recent event history, returned by `GET /api/v1/tasks/jobs/{id}`.
#[derive(Clone, Debug, Serialize, ToSchema)]
pub struct TaskJobSnapshot {
    pub id: Uuid,
    pub task_name: String,
    pub args: Vec<String>,
    pub channel: String,
    pub status: String,
    pub stage: Option<String>,
    pub progress: Option<u8>,
    pub message: String,
    pub error: Option<String>,
    pub result: Option<Value>,
    pub started_at: String,
    pub finished_at: Option<String>,
    pub created_by: Option<Uuid>,
    pub events: Vec<TaskProgressEvent>,
}

impl TaskJobSnapshot {
    pub fn summary(&self) -> TaskJobSummary {
        TaskJobSummary {
            id: self.id,
            task_name: self.task_name.clone(),
            args: self.args.clone(),
            channel: self.channel.clone(),
            status: self.status.clone(),
            stage: self.stage.clone(),
            progress: self.progress,
            message: self.message.clone(),
            error: self.error.clone(),
            result: self.result.clone(),
            started_at: self.started_at.clone(),
            finished_at: self.finished_at.clone(),
            created_by: self.created_by,
        }
    }
}

/// In-memory registry of active and recent task jobs triggered via HTTP.
#[derive(Default)]
pub struct TaskRegistry {
    jobs: RwLock<HashMap<Uuid, TaskJobSnapshot>>,
}

pub static REGISTRY: LazyLock<TaskRegistry> = LazyLock::new(TaskRegistry::default);

impl TaskRegistry {
    /// Creates a new queued job and broadcasts its initial `queued` event.
    pub fn create(&self, task_name: &str, args: Vec<String>, created_by: Option<Uuid>) -> TaskJobSnapshot {
        let id = Uuid::now_v7();
        let now = Utc::now().to_rfc3339();
        let channel = task_channel(id);
        let init_event = TaskProgressEvent {
            job_id: id,
            task_name: task_name.to_owned(),
            status: "queued".to_owned(),
            stage: None,
            progress: Some(0),
            message: format!("Queued task {task_name}"),
            data: None,
            timestamp: now.clone(),
        };
        let snapshot = TaskJobSnapshot {
            id,
            task_name: task_name.to_owned(),
            args,
            channel: channel.clone(),
            status: "queued".to_owned(),
            stage: None,
            progress: Some(0),
            message: init_event.message.clone(),
            error: None,
            result: None,
            started_at: now,
            finished_at: None,
            created_by,
            events: vec![init_event.clone()],
        };

        {
            let mut map = self.jobs.write().unwrap();
            if map.len() >= MAX_JOBS {
                // Evict oldest finished job first, or oldest overall if all are still running.
                let victim = map
                    .values()
                    .filter(|j| j.finished_at.is_some())
                    .min_by(|a, b| a.started_at.cmp(&b.started_at))
                    .or_else(|| map.values().min_by(|a, b| a.started_at.cmp(&b.started_at)))
                    .map(|j| j.id);
                if let Some(vid) = victim {
                    map.remove(&vid);
                }
            }
            map.insert(id, snapshot.clone());
        }

        broadcast_event(&channel, &init_event);
        snapshot
    }

    /// Updates job state, records the event in history, and publishes it to WebSocket subscribers.
    pub fn record_event(&self, event: TaskProgressEvent) {
        let channel = task_channel(event.job_id);
        {
            let mut map = self.jobs.write().unwrap();
            if let Some(job) = map.get_mut(&event.job_id) {
                job.status = event.status.clone();
                if event.stage.is_some() {
                    job.stage = event.stage.clone();
                }
                if event.progress.is_some() {
                    job.progress = event.progress;
                }
                job.message = event.message.clone();
                match event.status.as_str() {
                    "completed" => {
                        job.result = event.data.clone();
                        job.finished_at = Some(event.timestamp.clone());
                    }
                    "failed" => {
                        job.error = Some(event.message.clone());
                        job.finished_at = Some(event.timestamp.clone());
                    }
                    _ => {}
                }
                if job.events.len() >= MAX_EVENTS_PER_JOB {
                    job.events.remove(0);
                }
                job.events.push(event.clone());
            }
        }
        broadcast_event(&channel, &event);
    }

    pub fn list(&self) -> Vec<TaskJobSummary> {
        let map = self.jobs.read().unwrap();
        let mut items: Vec<TaskJobSummary> = map.values().map(TaskJobSnapshot::summary).collect();
        items.sort_by(|a, b| b.started_at.cmp(&a.started_at).then_with(|| b.id.cmp(&a.id)));
        items
    }

    pub fn get(&self, id: Uuid) -> Option<TaskJobSnapshot> {
        let map = self.jobs.read().unwrap();
        map.get(&id).cloned()
    }
}

fn broadcast_event(channel: &str, event: &TaskProgressEvent) {
    if let Ok(value) = serde_json::to_value(event) {
        publish_event(channel, value.clone());
        publish_event(ALL_TASKS_CHANNEL, value);
    }
}

/// Handle passed to `Task::run_with_progress` so tasks can stream live status updates over WebSocket.
#[derive(Clone, Debug)]
pub struct TaskProgress {
    job_id: Uuid,
    task_name: String,
    noop: bool,
    finished: Arc<AtomicBool>,
}

impl TaskProgress {
    pub fn new(job_id: Uuid, task_name: impl Into<String>) -> Self {
        Self {
            job_id,
            task_name: task_name.into(),
            noop: false,
            finished: Arc::new(AtomicBool::new(false)),
        }
    }

    /// No-op reporter used when tasks are executed from the CLI.
    pub fn noop(task_name: impl Into<String>) -> Self {
        Self {
            job_id: Uuid::nil(),
            task_name: task_name.into(),
            noop: true,
            finished: Arc::new(AtomicBool::new(false)),
        }
    }

    pub fn job_id(&self) -> Uuid {
        self.job_id
    }

    pub fn is_finished(&self) -> bool {
        self.finished.load(Ordering::Relaxed)
    }

    pub fn emit(
        &self,
        status: impl Into<String>,
        stage: Option<impl Into<String>>,
        progress: Option<u8>,
        message: impl Into<String>,
        data: Option<Value>,
    ) {
        let status = status.into();
        if status == "completed" || status == "failed" {
            self.finished.store(true, Ordering::Relaxed);
        }
        if self.noop {
            return;
        }
        REGISTRY.record_event(TaskProgressEvent {
            job_id: self.job_id,
            task_name: self.task_name.clone(),
            status,
            stage: stage.map(Into::into),
            progress: progress.map(|p| p.min(100)),
            message: message.into(),
            data,
            timestamp: Utc::now().to_rfc3339(),
        });
    }

    pub fn info(&self, stage: Option<&str>, progress: Option<u8>, message: impl Into<String>) {
        self.emit("running", stage, progress, message, None);
    }

    pub fn stage_done(&self, stage: &str, progress: u8, message: impl Into<String>, data: Option<Value>) {
        self.emit("running", Some(stage), Some(progress), message, data);
    }

    pub fn complete(&self, message: impl Into<String>, result: Option<Value>) {
        self.emit("completed", Some("done"), Some(100), message, result);
    }

    pub fn fail(&self, message: impl Into<String>) {
        self.emit("failed", None::<&str>, None, message, None);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registry_tracks_lifecycle_and_events() {
        let reg = TaskRegistry::default();
        let snap = reg.create("compliance:analyze-iforest", vec!["--academic-year=2023".into()], None);
        assert_eq!(snap.status, "queued");
        assert_eq!(snap.channel, format!("task:{}", snap.id));
        assert_eq!(snap.events.len(), 1);

        reg.record_event(TaskProgressEvent {
            job_id: snap.id,
            task_name: snap.task_name.clone(),
            status: "running".into(),
            stage: Some("iforest".into()),
            progress: Some(50),
            message: "Scoring".into(),
            data: None,
            timestamp: Utc::now().to_rfc3339(),
        });
        reg.record_event(TaskProgressEvent {
            job_id: snap.id,
            task_name: snap.task_name.clone(),
            status: "completed".into(),
            stage: Some("done".into()),
            progress: Some(100),
            message: "Finished".into(),
            data: Some(serde_json::json!({ "rows": 42 })),
            timestamp: Utc::now().to_rfc3339(),
        });

        let got = reg.get(snap.id).unwrap();
        assert_eq!(got.status, "completed");
        assert_eq!(got.progress, Some(100));
        assert_eq!(got.result, Some(serde_json::json!({ "rows": 42 })));
        assert!(got.finished_at.is_some());
        assert_eq!(got.events.len(), 3);
    }
}
