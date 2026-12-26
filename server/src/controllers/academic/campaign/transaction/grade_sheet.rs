//! The grade sheet of a class (`teaches/{id}/grade-sheet`): read it, save marks, finalise the grades and give a class
//! its default components. The rules live in `services::grading`; the routes reuse existing permissions, so no
//! permission data has to change.

use salvo::prelude::*;
use sea_orm::{DatabaseConnection, TransactionTrait};
use uuid::Uuid;

use crate::dtos::academic::campaign::transaction::grade_sheet::{GradeSheetResponse, SaveGradeSheetRequest, SaveGradeSheetResponse};
use crate::middleware::auth::auth_user_id;
use crate::services::auth::data_scope::DataScope;
use crate::services::class_lock::ensure_teach_open;
use crate::services::grading;

/// Most rows saved at once
const MAX_ROWS: usize = 500;

fn internal(e: sea_orm::DbErr) -> StatusError {
    StatusError::internal_server_error().brief(e.to_string())
}

fn database(depot: &Depot) -> Result<&DatabaseConnection, StatusError> {
    depot.get_typed::<DatabaseConnection>().map_err(|_| StatusError::internal_server_error().brief("Database connection missing"))
}

fn teach_id(req: &Request) -> Result<Uuid, StatusError> {
    req.param::<String>("id")
        .and_then(|id| Uuid::parse_str(&id).ok())
        .ok_or_else(|| StatusError::bad_request().brief("Invalid UUID format"))
}

#[endpoint(tags("Academic - Campaign - Transaction - Teach"), status_codes(200, 400, 403, 404, 500), parameters(("id" = uuid::Uuid, Path)))]
pub async fn show(req: &mut Request, depot: &mut Depot) -> Result<Json<GradeSheetResponse>, StatusError> {
    let db = database(depot)?;
    let scope = DataScope::resolve(db, depot).await?;
    let teach = grading::grading_class(db, &scope, teach_id(req)?).await?;
    Ok(Json(grading::load_sheet(db, &teach).await?))
}

/// Saves component marks; the final mark and grade of each row follow from them.
#[endpoint(tags("Academic - Campaign - Transaction - Teach"), status_codes(200, 400, 403, 404, 409, 500), parameters(("id" = uuid::Uuid, Path)))]
pub async fn save(req: &mut Request, depot: &mut Depot) -> Result<Json<SaveGradeSheetResponse>, StatusError> {
    let db = database(depot)?;
    let scope = DataScope::resolve(db, depot).await?;
    let id = teach_id(req)?;
    let payload: SaveGradeSheetRequest = req
        .parse_json()
        .await
        .map_err(|e| StatusError::bad_request().brief(format!("Invalid JSON payload: {e}")))?;
    if payload.rows.is_empty() || payload.rows.len() > MAX_ROWS {
        return Err(StatusError::bad_request().brief(format!("Send between 1 and {MAX_ROWS} rows")));
    }
    let teach = grading::grading_class(db, &scope, id).await?;
    ensure_teach_open(db, &scope, Some(teach.id)).await?;

    let txn = db.begin().await.map_err(internal)?;
    let (saved, failed) = grading::save_marks(&txn, &teach, &payload.rows, auth_user_id(depot)).await?;
    txn.commit().await.map_err(internal)?;
    Ok(Json(SaveGradeSheetResponse { saved, failed, sheet: grading::load_sheet(db, &teach).await? }))
}

/// Makes every grade of the class final. A lecturer cannot undo this.
#[endpoint(tags("Academic - Campaign - Transaction - Teach"), status_codes(200, 400, 403, 404, 409, 500), parameters(("id" = uuid::Uuid, Path)))]
pub async fn finalise(req: &mut Request, depot: &mut Depot) -> Result<Json<GradeSheetResponse>, StatusError> {
    let db = database(depot)?;
    let scope = DataScope::resolve(db, depot).await?;
    let teach = grading::grading_class(db, &scope, teach_id(req)?).await?;

    let txn = db.begin().await.map_err(internal)?;
    grading::finalise(&txn, &teach, auth_user_id(depot)).await?;
    txn.commit().await.map_err(internal)?;
    Ok(Json(grading::load_sheet(db, &teach).await?))
}

/// Gives a class without components the ones its course plans, otherwise the standard five.
#[endpoint(tags("Academic - Campaign - Transaction - Teach"), status_codes(200, 400, 403, 404, 409, 500), parameters(("id" = uuid::Uuid, Path)))]
pub async fn seed_components(req: &mut Request, depot: &mut Depot) -> Result<Json<GradeSheetResponse>, StatusError> {
    let db = database(depot)?;
    let scope = DataScope::resolve(db, depot).await?;
    let teach = grading::grading_class(db, &scope, teach_id(req)?).await?;
    ensure_teach_open(db, &scope, Some(teach.id)).await?;
    grading::ensure_components_editable(db, &scope, Some(teach.id)).await?;

    let txn = db.begin().await.map_err(internal)?;
    grading::seed_components(&txn, &teach, auth_user_id(depot)).await?;
    txn.commit().await.map_err(internal)?;
    Ok(Json(grading::load_sheet(db, &teach).await?))
}
