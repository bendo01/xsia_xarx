use salvo::prelude::*;
use sea_orm::DatabaseConnection;
use uuid::Uuid;

use crate::controllers::ai::require_administrator;
use crate::dtos::task::{RunTaskRequest, RunTaskResponse, TaskInfoResponse};
use crate::middleware::auth::auth_user_id;
use crate::middleware::rbac::NamedRouterExt;
use crate::tasks::progress::{REGISTRY, TaskJobSnapshot, TaskJobSummary, TaskProgress};
use crate::tasks::{find_task, get_tasks};

/// Tasks that always block waiting for terminal stdin prompts and cannot run via HTTP.
const INTERACTIVE_ONLY_TASKS: &[&str] = &[
    "utility:feeder-add-credential",
    "utility:preference-add-mail-server",
    "utility:preference-add-openwa",
    "utility:preference-add-telegram",
];

pub fn router() -> Router {
    Router::with_path("tasks")
        .get_named("tasks.list", list)
        .push(Router::with_path("run").post_named("tasks.run", run))
        .push(
            Router::with_path("jobs")
                .get_named("tasks.jobs.list", list_jobs)
                .push(Router::with_path("{id}").get_named("tasks.jobs.show", show_job)),
        )
}

/// List all registered tasks that can be executed.
#[endpoint(tags("Tasks"), status_codes(200, 403))]
pub async fn list(depot: &mut Depot) -> Result<Json<Vec<TaskInfoResponse>>, StatusError> {
    require_administrator(depot)?;
    let items = get_tasks()
        .into_iter()
        .map(|t| TaskInfoResponse {
            name: t.name().to_owned(),
            description: t.description().to_owned(),
        })
        .collect();
    Ok(Json(items))
}

/// Trigger any registered task asynchronously and monitor its live progress over WebSocket.
#[endpoint(tags("Tasks"), status_codes(202, 400, 403, 404, 500))]
pub async fn run(req: &mut Request, depot: &mut Depot, res: &mut Response) -> Result<Json<RunTaskResponse>, StatusError> {
    require_administrator(depot)?;
    let db = depot
        .get_typed::<DatabaseConnection>()
        .map_err(|_| StatusError::internal_server_error().brief("Database connection missing"))?
        .clone();

    let payload: RunTaskRequest = req
        .parse_json()
        .await
        .map_err(|e| StatusError::bad_request().brief(format!("Invalid request body: {e}")))?;

    let name = payload.name.trim();
    if name.is_empty() {
        return Err(StatusError::bad_request().brief("Task name is required"));
    }

    let (task, warning) = find_task(name)
        .ok_or_else(|| StatusError::not_found().brief(format!("Task '{name}' not found")))?;
    let canonical_name = task.name().to_owned();
    let args = payload.args.unwrap_or_default();
    if INTERACTIVE_ONLY_TASKS.contains(&canonical_name.as_str()) {
        return Err(StatusError::bad_request().brief(format!(
            "Task '{canonical_name}' requires interactive terminal input and must be run via CLI"
        )));
    }
    if canonical_name == "utility:hash-password" && args.is_empty() {
        return Err(StatusError::bad_request().brief(
            "Task 'utility:hash-password' requires a password argument when run via HTTP",
        ));
    }
    let user_id = auth_user_id(depot);

    let snapshot = REGISTRY.create(&canonical_name, args.clone(), user_id);
    let reporter = TaskProgress::new(snapshot.id, &canonical_name);
    if let Some(msg) = warning {
        reporter.info(None, Some(0), msg);
    }

    tokio::spawn(async move {
        let outcome = task
            .run_with_progress(&db, &args, &reporter)
            .await
            .map_err(|e| e.to_string());
        match outcome {
            Ok(()) => {
                if !reporter.is_finished() {
                    reporter.complete("Task completed", None);
                }
            }
            Err(err) => {
                reporter.fail(err);
            }
        }
    });

    let websocket_url = format!("/api/v1/realtime/ws?channel={}", snapshot.channel);
    res.status_code(StatusCode::ACCEPTED);
    Ok(Json(RunTaskResponse {
        job_id: snapshot.id,
        task_name: canonical_name,
        status: snapshot.status,
        channel: snapshot.channel,
        websocket_url,
    }))
}

/// List recent and currently running task jobs (newest first).
#[endpoint(tags("Tasks"), status_codes(200, 403))]
pub async fn list_jobs(depot: &mut Depot) -> Result<Json<Vec<TaskJobSummary>>, StatusError> {
    require_administrator(depot)?;
    Ok(Json(REGISTRY.list()))
}

/// Fetch one task job's current state and recorded progress event history.
#[endpoint(tags("Tasks"), status_codes(200, 400, 403, 404), parameters(("id" = uuid::Uuid, Path)))]
pub async fn show_job(req: &mut Request, depot: &mut Depot) -> Result<Json<TaskJobSnapshot>, StatusError> {
    require_administrator(depot)?;
    let id = req
        .param::<Uuid>("id")
        .ok_or_else(|| StatusError::bad_request().brief("Invalid task job id"))?;
    let job = REGISTRY
        .get(id)
        .ok_or_else(|| StatusError::not_found().brief("Task job not found"))?;
    Ok(Json(job))
}
