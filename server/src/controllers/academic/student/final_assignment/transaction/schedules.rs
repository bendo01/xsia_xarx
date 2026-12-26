use std::collections::HashMap;
use chrono::Utc;
use salvo::prelude::*;
use sea_orm::{
    ActiveModelTrait, ColumnTrait, DatabaseConnection, EntityTrait, IntoActiveModel, PaginatorTrait,
    QueryFilter, QueryOrder, Set, TransactionTrait, Condition, QuerySelect,
};
use uuid::Uuid;
use validator::Validate;

use crate::dtos::academic::student::final_assignment::transaction::schedules::{
    CreateScheduleRequest, ScheduleQuery, ScheduleResponse, PaginatedScheduleResponse,
    UpdateScheduleRequest, ScheduleOptionRequest,
};
use crate::dtos::common::reference::{MessageResponse, OptionItem};
use crate::models::academic::student::final_assignment::transaction::schedules as entity_mod;
use crate::models::academic::student::final_assignment::reference::stages as stage_mod;
use crate::models::building::master::rooms as room_mod;
use crate::middleware::auth::auth_user_id;
use crate::services::auth::data_scope::DataScope;

#[endpoint(tags("Academic - Student - Final_Assignment - Transaction - Schedule"), status_codes(200, 500))]
pub async fn index(
    req: &mut Request,
    depot: &mut Depot,
) -> Result<Json<PaginatedScheduleResponse>, StatusError> {
    let db = depot.get_typed::<DatabaseConnection>().map_err(|_| {
        StatusError::internal_server_error().brief("Database connection missing")
    })?;
    let scope = DataScope::resolve(db, depot).await?;

    let query: ScheduleQuery = req.parse_queries().unwrap_or_default();
    let page = query.page.unwrap_or(1);
    let page_size = query.page_size.unwrap_or(10);

    let select = scope.apply(entity_mod::Entity::find().filter(entity_mod::Column::DeletedAt.is_null()));

    let paginator = select
        .order_by_asc(entity_mod::Column::Id)
        .paginate(db, page_size);

    let total = paginator.num_items().await.map_err(|e| StatusError::internal_server_error().brief(e.to_string()))?;
    let total_pages = (total as f64 / page_size as f64).ceil() as u64;

    let items = paginator.fetch_page(page.saturating_sub(1)).await.map_err(|e| StatusError::internal_server_error().brief(e.to_string()))?;

    let data = items.into_iter().map(|item| ScheduleResponse {
            id: item.id,
            ecree_number: item.ecree_number,
            schedule_date: item.schedule_date,
            schedule_time: item.schedule_time,
            submission_id: item.submission_id,
            detail_activity_id: item.detail_activity_id,
            stage_id: item.stage_id,
            room_id: item.room_id,
            zoom_meeting: item.zoom_meeting,
            created_at: item.created_at,
            updated_at: item.updated_at,
            deleted_at: item.deleted_at,
            sync_at: item.sync_at,
            created_by: item.created_by,
            updated_by: item.updated_by,

    }).collect();

    Ok(Json(PaginatedScheduleResponse {
        data,
        total,
        page,
        page_size,
        total_pages,
    }))
}

#[endpoint(tags("Academic - Student - Final_Assignment - Transaction - Schedule"), status_codes(200, 400, 404, 500), parameters(("id" = uuid::Uuid, Path)))]
pub async fn show(
    req: &mut Request,
    depot: &mut Depot,
) -> Result<Json<ScheduleResponse>, StatusError> {
    let db = depot.get_typed::<DatabaseConnection>().map_err(|_| {
        StatusError::internal_server_error().brief("Database connection missing")
    })?;
    let scope = DataScope::resolve(db, depot).await?;

    let id_str = req.param::<String>("id").ok_or_else(|| StatusError::bad_request().brief("Missing parameter id"))?;
    let id = Uuid::parse_str(&id_str).map_err(|_| StatusError::bad_request().brief("Invalid UUID format"))?;

    let item = scope.apply(entity_mod::Entity::find_by_id(id))
        .filter(entity_mod::Column::DeletedAt.is_null())
        .one(db)
        .await
        .map_err(|e| StatusError::internal_server_error().brief(e.to_string()))?
        .ok_or_else(|| StatusError::not_found().brief("Schedule not found"))?;

    Ok(Json(ScheduleResponse {
            id: item.id,
            ecree_number: item.ecree_number,
            schedule_date: item.schedule_date,
            schedule_time: item.schedule_time,
            submission_id: item.submission_id,
            detail_activity_id: item.detail_activity_id,
            stage_id: item.stage_id,
            room_id: item.room_id,
            zoom_meeting: item.zoom_meeting,
            created_at: item.created_at,
            updated_at: item.updated_at,
            deleted_at: item.deleted_at,
            sync_at: item.sync_at,
            created_by: item.created_by,
            updated_by: item.updated_by,

    }))
}#[endpoint(tags("Academic - Student - Final_Assignment - Transaction - Schedule"), status_codes(200, 400, 500))]
pub async fn store(
        req: &mut Request,
        depot: &mut Depot,
) -> Result<Json<ScheduleResponse>, StatusError> {
        let db = depot.get_typed::<DatabaseConnection>().map_err(|_| {
            StatusError::internal_server_error().brief("Database connection missing")
        })?;
        let scope = DataScope::resolve(db, depot).await?;

        let payload: CreateScheduleRequest = req.parse_json().await.map_err(|e| {
            StatusError::bad_request().brief(format!("Invalid JSON payload: {}", e))
        })?;

        payload.validate().map_err(|e| StatusError::bad_request().brief(e.to_string()))?;

        let now = Utc::now().naive_utc();
        let new_id = Uuid::new_v4();

        let active_model = entity_mod::ActiveModel {
            id: Set(new_id),
        ecree_number: Set(payload.ecree_number),
        schedule_date: Set(payload.schedule_date),
        schedule_time: Set(payload.schedule_time),
        submission_id: Set(payload.submission_id),
        detail_activity_id: Set(payload.detail_activity_id),
        stage_id: Set(payload.stage_id),
        room_id: Set(payload.room_id),
        zoom_meeting: Set(payload.zoom_meeting),
        created_at: Set(Some(now)),
        updated_at: Set(Some(now)),
        deleted_at: Set(None),
        sync_at: Set(None),
        created_by: Set(auth_user_id(depot)),
        updated_by: Set(auth_user_id(depot)),
    };

        let txn = db.begin().await.map_err(|e| StatusError::internal_server_error().brief(e.to_string()))?;
        let item = active_model.insert(&txn).await.map_err(|e| StatusError::internal_server_error().brief(e.to_string()))?;
        scope.ensure_visible::<entity_mod::Entity, _>(&txn, item.id).await?;
        txn.commit().await.map_err(|e| StatusError::internal_server_error().brief(e.to_string()))?;

        Ok(Json(ScheduleResponse {
            id: item.id,
            ecree_number: item.ecree_number,
            schedule_date: item.schedule_date,
            schedule_time: item.schedule_time,
            submission_id: item.submission_id,
            detail_activity_id: item.detail_activity_id,
            stage_id: item.stage_id,
            room_id: item.room_id,
            zoom_meeting: item.zoom_meeting,
            created_at: item.created_at,
            updated_at: item.updated_at,
            deleted_at: item.deleted_at,
            sync_at: item.sync_at,
            created_by: item.created_by,
            updated_by: item.updated_by,

        }))
}

#[endpoint(tags("Academic - Student - Final_Assignment - Transaction - Schedule"), status_codes(200, 400, 404, 500), parameters(("id" = uuid::Uuid, Path)))]
pub async fn update(
        req: &mut Request,
        depot: &mut Depot,
) -> Result<Json<ScheduleResponse>, StatusError> {
        let db = depot.get_typed::<DatabaseConnection>().map_err(|_| {
            StatusError::internal_server_error().brief("Database connection missing")
        })?;
        let scope = DataScope::resolve(db, depot).await?;

        let id_str = req.param::<String>("id").ok_or_else(|| StatusError::bad_request().brief("Missing parameter id"))?;
        let id = Uuid::parse_str(&id_str).map_err(|_| StatusError::bad_request().brief("Invalid UUID format"))?;

        let payload: UpdateScheduleRequest = req.parse_json().await.map_err(|e| {
            StatusError::bad_request().brief(format!("Invalid JSON payload: {}", e))
        })?;

        payload.validate().map_err(|e| StatusError::bad_request().brief(e.to_string()))?;

        let existing = scope.apply(entity_mod::Entity::find_by_id(id))
            .filter(entity_mod::Column::DeletedAt.is_null())
            .one(db)
            .await
            .map_err(|e| StatusError::internal_server_error().brief(e.to_string()))?
            .ok_or_else(|| StatusError::not_found().brief("Schedule not found"))?;

        let now = Utc::now().naive_utc();
        let mut active_model = existing.into_active_model();

    if let Some(ecree_number) = payload.ecree_number {
            active_model.ecree_number = Set(Some(ecree_number));
        }
    if let Some(schedule_date) = payload.schedule_date {
            active_model.schedule_date = Set(Some(schedule_date));
        }
    if let Some(schedule_time) = payload.schedule_time {
            active_model.schedule_time = Set(Some(schedule_time));
        }
    if let Some(submission_id) = payload.submission_id {
            active_model.submission_id = Set(Some(submission_id));
        }
    if let Some(detail_activity_id) = payload.detail_activity_id {
            active_model.detail_activity_id = Set(detail_activity_id);
        }
    if let Some(stage_id) = payload.stage_id {
            active_model.stage_id = Set(stage_id);
        }
    if let Some(room_id) = payload.room_id {
            active_model.room_id = Set(Some(room_id));
        }
    if let Some(zoom_meeting) = payload.zoom_meeting {
            active_model.zoom_meeting = Set(Some(zoom_meeting));
        }
    active_model.updated_at = Set(Some(now));
    active_model.updated_by = Set(auth_user_id(depot));

        let txn = db.begin().await.map_err(|e| StatusError::internal_server_error().brief(e.to_string()))?;
        let item = active_model.update(&txn).await.map_err(|e| StatusError::internal_server_error().brief(e.to_string()))?;
        scope.ensure_visible::<entity_mod::Entity, _>(&txn, item.id).await?;
        txn.commit().await.map_err(|e| StatusError::internal_server_error().brief(e.to_string()))?;

        Ok(Json(ScheduleResponse {
            id: item.id,
            ecree_number: item.ecree_number,
            schedule_date: item.schedule_date,
            schedule_time: item.schedule_time,
            submission_id: item.submission_id,
            detail_activity_id: item.detail_activity_id,
            stage_id: item.stage_id,
            room_id: item.room_id,
            zoom_meeting: item.zoom_meeting,
            created_at: item.created_at,
            updated_at: item.updated_at,
            deleted_at: item.deleted_at,
            sync_at: item.sync_at,
            created_by: item.created_by,
            updated_by: item.updated_by,

        }))
}
#[endpoint(tags("Academic - Student - Final_Assignment - Transaction - Schedule"), status_codes(200, 400, 404, 500), parameters(("id" = uuid::Uuid, Path)))]
pub async fn delete(
        req: &mut Request,
        depot: &mut Depot,
) -> Result<Json<MessageResponse>, StatusError> {
        let db = depot.get_typed::<DatabaseConnection>().map_err(|_| {
            StatusError::internal_server_error().brief("Database connection missing")
        })?;
        let scope = DataScope::resolve(db, depot).await?;

        let id_str = req.param::<String>("id").ok_or_else(|| StatusError::bad_request().brief("Missing parameter id"))?;
        let id = Uuid::parse_str(&id_str).map_err(|_| StatusError::bad_request().brief("Invalid UUID format"))?;

        let existing = scope.apply(entity_mod::Entity::find_by_id(id))
            .filter(entity_mod::Column::DeletedAt.is_null())
            .one(db)
            .await
            .map_err(|e| StatusError::internal_server_error().brief(e.to_string()))?
            .ok_or_else(|| StatusError::not_found().brief("Schedule not found"))?;

        let now = Utc::now().naive_utc();
        let mut active_model = existing.into_active_model();

        active_model.deleted_at = Set(Some(now));
        active_model.updated_at = Set(Some(now));
        active_model.updated_by = Set(auth_user_id(depot));

        active_model.update(db).await.map_err(|e| StatusError::internal_server_error().brief(e.to_string()))?;

        Ok(Json(MessageResponse {
            message: "Schedule deleted successfully".to_string(),
        }))
}

#[endpoint(tags("Academic - Student - Final_Assignment - Transaction - Schedule"), status_codes(200, 500))]
pub async fn option_select(
    req: &mut Request,
    depot: &mut Depot,
) -> Result<Json<Vec<OptionItem>>, StatusError> {
    let db = depot.get_typed::<DatabaseConnection>().map_err(|_| {
        StatusError::internal_server_error().brief("Database connection missing")
    })?;

    let payload: ScheduleOptionRequest = req
        .parse_json()
        .await
        .ok()
        .or_else(|| req.parse_queries().ok())
        .unwrap_or_default();

    let mut select = entity_mod::Entity::find().filter(entity_mod::Column::DeletedAt.is_null());
    let mut is_scoped = false;

    if let Some(submission_id) = payload.submission_id {
        select = select.filter(entity_mod::Column::SubmissionId.eq(submission_id));
        is_scoped = true;
    }

    if let Some(detail_activity_id) = payload.detail_activity_id {
        select = select.filter(entity_mod::Column::DetailActivityId.eq(detail_activity_id));
        is_scoped = true;
    }

    if let Some(stage_id) = payload.stage_id {
        select = select.filter(entity_mod::Column::StageId.eq(stage_id));
        is_scoped = true;
    }

    if let Some(ref search) = payload.search {
        let search_trimmed = search.trim();
        if !search_trimmed.is_empty() {
            let stage_ids: Vec<Uuid> = stage_mod::Entity::find()
                .filter(stage_mod::Column::DeletedAt.is_null())
                .filter(stage_mod::Column::Name.contains(search_trimmed))
                .select_only()
                .column(stage_mod::Column::Id)
                .into_tuple()
                .all(db)
                .await
                .map_err(|e| StatusError::internal_server_error().brief(e.to_string()))?;

            let room_ids: Vec<Uuid> = room_mod::Entity::find()
                .filter(room_mod::Column::DeletedAt.is_null())
                .filter(room_mod::Column::Name.contains(search_trimmed))
                .select_only()
                .column(room_mod::Column::Id)
                .into_tuple()
                .all(db)
                .await
                .map_err(|e| StatusError::internal_server_error().brief(e.to_string()))?;

            select = select.filter(
                Condition::any()
                    .add(entity_mod::Column::StageId.is_in(stage_ids))
                    .add(entity_mod::Column::RoomId.is_in(room_ids)),
            );
        }
    }

    // Unscoped requests are capped; slim-select narrows the list through `search`.
    if !is_scoped {
        select = select.limit(100);
    }

    let items = select
        .all(db)
        .await
        .map_err(|e| StatusError::internal_server_error().brief(e.to_string()))?;

    let stage_names: HashMap<Uuid, String> = stage_mod::Entity::find()
        .filter(stage_mod::Column::Id.is_in(items.iter().map(|item| item.stage_id).collect::<Vec<_>>()))
        .all(db)
        .await
        .map_err(|e| StatusError::internal_server_error().brief(e.to_string()))?
        .into_iter()
        .map(|m| (m.id, m.name))
        .collect();

    let room_names: HashMap<Uuid, String> = room_mod::Entity::find()
        .filter(room_mod::Column::Id.is_in(items.iter().filter_map(|item| item.room_id).collect::<Vec<_>>()))
        .all(db)
        .await
        .map_err(|e| StatusError::internal_server_error().brief(e.to_string()))?
        .into_iter()
        .map(|m| (m.id, m.name))
        .collect();

    let mut data: Vec<OptionItem> = items
        .into_iter()
        .map(|item| OptionItem {
            id: item.id,
            name: [
                stage_names.get(&item.stage_id).cloned(),
                item.room_id.and_then(|id| room_names.get(&id).cloned()),
            ]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>()
            .join(" - "),
        })
        .collect();
    data.sort_by(|a, b| a.name.cmp(&b.name));

    Ok(Json(data))
}
