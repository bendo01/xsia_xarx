use chrono::Utc;
use salvo::prelude::*;
use sea_orm::{
    ActiveModelTrait, ColumnTrait, Condition, DatabaseConnection, EntityTrait, IntoActiveModel,
    PaginatorTrait, QueryFilter, QueryOrder, Set,
};
use uuid::Uuid;
use validator::Validate;

use crate::dtos::building::master::rooms::{
    CreateRoomRequest, RoomQuery, RoomResponse, PaginatedRoomResponse, UpdateRoomRequest,
    RoomOptionRequest,
};
use crate::dtos::common::reference::{MessageResponse, OptionItem};
use crate::models::building::master::rooms as entity_mod;
use crate::middleware::auth::auth_user_id;

#[endpoint(tags("Building - Master - Room"), status_codes(200, 500))]
pub async fn index(
    req: &mut Request,
    depot: &mut Depot,
) -> Result<Json<PaginatedRoomResponse>, StatusError> {
    let db = depot.get_typed::<DatabaseConnection>().map_err(|_| {
        StatusError::internal_server_error().brief("Database connection missing")
    })?;

    let query: RoomQuery = req.parse_queries().unwrap_or_default();
    let page = query.page.unwrap_or(1);
    let page_size = query.page_size.unwrap_or(10);

    let mut select = entity_mod::Entity::find().filter(entity_mod::Column::DeletedAt.is_null());

    if let Some(ref name) = query.name {
        select = select.filter(entity_mod::Column::Name.contains(name));
    }
    if let Some(building_id) = query.building_id {
        select = select.filter(entity_mod::Column::BuildingId.eq(building_id));
    }
    if let Some(unit_id) = query.unit_id {
        // A unit's own rooms, and (on request) the shared ones that belong to no unit.
        let own = Condition::any().add(entity_mod::Column::UnitId.eq(unit_id));
        select = select.filter(if query.include_shared.unwrap_or(false) {
            own.add(entity_mod::Column::UnitId.is_null())
        } else {
            own
        });
    }

    let paginator = select
        .order_by_asc(entity_mod::Column::Name)
        .paginate(db, page_size);

    let total = paginator.num_items().await.map_err(|e| StatusError::internal_server_error().brief(e.to_string()))?;
    let total_pages = (total as f64 / page_size as f64).ceil() as u64;

    let items = paginator.fetch_page(page.saturating_sub(1)).await.map_err(|e| StatusError::internal_server_error().brief(e.to_string()))?;

    let data = items.into_iter().map(|item| RoomResponse {
            id: item.id,
            alphabet_code: item.alphabet_code,
            name: item.name.clone(),
            long: item.long,
            wide: item.wide,
            high: item.high,
            room_type_id: item.room_type_id,
            unit_id: item.unit_id,
            building_id: item.building_id,
            condition_id: item.condition_id,
            created_at: item.created_at,
            updated_at: item.updated_at,
            deleted_at: item.deleted_at,
            sync_at: item.sync_at,
            created_by: item.created_by,
            updated_by: item.updated_by,

    }).collect();

    Ok(Json(PaginatedRoomResponse {
        data,
        total,
        page,
        page_size,
        total_pages,
    }))
}

#[endpoint(tags("Building - Master - Room"), status_codes(200, 400, 404, 500), parameters(("id" = uuid::Uuid, Path)))]
pub async fn show(
    req: &mut Request,
    depot: &mut Depot,
) -> Result<Json<RoomResponse>, StatusError> {
    let db = depot.get_typed::<DatabaseConnection>().map_err(|_| {
        StatusError::internal_server_error().brief("Database connection missing")
    })?;

    let id_str = req.param::<String>("id").ok_or_else(|| StatusError::bad_request().brief("Missing parameter id"))?;
    let id = Uuid::parse_str(&id_str).map_err(|_| StatusError::bad_request().brief("Invalid UUID format"))?;

    let item = entity_mod::Entity::find_by_id(id)
        .filter(entity_mod::Column::DeletedAt.is_null())
        .one(db)
        .await
        .map_err(|e| StatusError::internal_server_error().brief(e.to_string()))?
        .ok_or_else(|| StatusError::not_found().brief("Room not found"))?;

    Ok(Json(RoomResponse {
            id: item.id,
            alphabet_code: item.alphabet_code,
            name: item.name.clone(),
            long: item.long,
            wide: item.wide,
            high: item.high,
            room_type_id: item.room_type_id,
            unit_id: item.unit_id,
            building_id: item.building_id,
            condition_id: item.condition_id,
            created_at: item.created_at,
            updated_at: item.updated_at,
            deleted_at: item.deleted_at,
            sync_at: item.sync_at,
            created_by: item.created_by,
            updated_by: item.updated_by,

    }))
}#[endpoint(tags("Building - Master - Room"), status_codes(200, 400, 500))]
pub async fn store(
        req: &mut Request,
        depot: &mut Depot,
) -> Result<Json<RoomResponse>, StatusError> {
        let db = depot.get_typed::<DatabaseConnection>().map_err(|_| {
            StatusError::internal_server_error().brief("Database connection missing")
        })?;

        let payload: CreateRoomRequest = req.parse_json().await.map_err(|e| {
            StatusError::bad_request().brief(format!("Invalid JSON payload: {}", e))
        })?;

        payload.validate().map_err(|e| StatusError::bad_request().brief(e.to_string()))?;

        let now = Utc::now().naive_utc();
        let new_id = Uuid::new_v4();

        let active_model = entity_mod::ActiveModel {
            id: Set(new_id),
        alphabet_code: Set(payload.alphabet_code),
        name: Set(payload.name),
        long: Set(payload.long),
        wide: Set(payload.wide),
        high: Set(payload.high),
        room_type_id: Set(payload.room_type_id),
        unit_id: Set(payload.unit_id),
        building_id: Set(payload.building_id),
        condition_id: Set(payload.condition_id),
        created_at: Set(Some(now)),
        updated_at: Set(Some(now)),
        deleted_at: Set(None),
        sync_at: Set(None),
        created_by: Set(auth_user_id(depot)),
        updated_by: Set(auth_user_id(depot)),
    };

        let item = active_model.insert(db).await.map_err(|e| StatusError::internal_server_error().brief(e.to_string()))?;

        Ok(Json(RoomResponse {
            id: item.id,
            alphabet_code: item.alphabet_code,
            name: item.name.clone(),
            long: item.long,
            wide: item.wide,
            high: item.high,
            room_type_id: item.room_type_id,
            unit_id: item.unit_id,
            building_id: item.building_id,
            condition_id: item.condition_id,
            created_at: item.created_at,
            updated_at: item.updated_at,
            deleted_at: item.deleted_at,
            sync_at: item.sync_at,
            created_by: item.created_by,
            updated_by: item.updated_by,

        }))
}

#[endpoint(tags("Building - Master - Room"), status_codes(200, 400, 404, 500), parameters(("id" = uuid::Uuid, Path)))]
pub async fn update(
        req: &mut Request,
        depot: &mut Depot,
) -> Result<Json<RoomResponse>, StatusError> {
        let db = depot.get_typed::<DatabaseConnection>().map_err(|_| {
            StatusError::internal_server_error().brief("Database connection missing")
        })?;

        let id_str = req.param::<String>("id").ok_or_else(|| StatusError::bad_request().brief("Missing parameter id"))?;
        let id = Uuid::parse_str(&id_str).map_err(|_| StatusError::bad_request().brief("Invalid UUID format"))?;

        let payload: UpdateRoomRequest = req.parse_json().await.map_err(|e| {
            StatusError::bad_request().brief(format!("Invalid JSON payload: {}", e))
        })?;

        payload.validate().map_err(|e| StatusError::bad_request().brief(e.to_string()))?;

        let existing = entity_mod::Entity::find_by_id(id)
            .filter(entity_mod::Column::DeletedAt.is_null())
            .one(db)
            .await
            .map_err(|e| StatusError::internal_server_error().brief(e.to_string()))?
            .ok_or_else(|| StatusError::not_found().brief("Room not found"))?;

        let now = Utc::now().naive_utc();
        let mut active_model = existing.into_active_model();

    if let Some(alphabet_code) = payload.alphabet_code {
            active_model.alphabet_code = Set(Some(alphabet_code));
        }
    if let Some(name) = payload.name {
            active_model.name = Set(name);
        }
    if let Some(long) = payload.long {
            active_model.long = Set(Some(long));
        }
    if let Some(wide) = payload.wide {
            active_model.wide = Set(Some(wide));
        }
    if let Some(high) = payload.high {
            active_model.high = Set(Some(high));
        }
    if let Some(room_type_id) = payload.room_type_id {
            active_model.room_type_id = Set(room_type_id);
        }
    if let Some(unit_id) = payload.unit_id {
            active_model.unit_id = Set(Some(unit_id));
        }
    if let Some(building_id) = payload.building_id {
            active_model.building_id = Set(building_id);
        }
    if let Some(condition_id) = payload.condition_id {
            active_model.condition_id = Set(condition_id);
        }
    active_model.updated_at = Set(Some(now));
    active_model.updated_by = Set(auth_user_id(depot));

        let item = active_model.update(db).await.map_err(|e| StatusError::internal_server_error().brief(e.to_string()))?;

        Ok(Json(RoomResponse {
            id: item.id,
            alphabet_code: item.alphabet_code,
            name: item.name.clone(),
            long: item.long,
            wide: item.wide,
            high: item.high,
            room_type_id: item.room_type_id,
            unit_id: item.unit_id,
            building_id: item.building_id,
            condition_id: item.condition_id,
            created_at: item.created_at,
            updated_at: item.updated_at,
            deleted_at: item.deleted_at,
            sync_at: item.sync_at,
            created_by: item.created_by,
            updated_by: item.updated_by,

        }))
}
#[endpoint(tags("Building - Master - Room"), status_codes(200, 400, 404, 500), parameters(("id" = uuid::Uuid, Path)))]
pub async fn delete(
        req: &mut Request,
        depot: &mut Depot,
) -> Result<Json<MessageResponse>, StatusError> {
        let db = depot.get_typed::<DatabaseConnection>().map_err(|_| {
            StatusError::internal_server_error().brief("Database connection missing")
        })?;

        let id_str = req.param::<String>("id").ok_or_else(|| StatusError::bad_request().brief("Missing parameter id"))?;
        let id = Uuid::parse_str(&id_str).map_err(|_| StatusError::bad_request().brief("Invalid UUID format"))?;

        let existing = entity_mod::Entity::find_by_id(id)
            .filter(entity_mod::Column::DeletedAt.is_null())
            .one(db)
            .await
            .map_err(|e| StatusError::internal_server_error().brief(e.to_string()))?
            .ok_or_else(|| StatusError::not_found().brief("Room not found"))?;

        let now = Utc::now().naive_utc();
        let mut active_model = existing.into_active_model();

        active_model.deleted_at = Set(Some(now));
        active_model.updated_at = Set(Some(now));
        active_model.updated_by = Set(auth_user_id(depot));

        active_model.update(db).await.map_err(|e| StatusError::internal_server_error().brief(e.to_string()))?;

        Ok(Json(MessageResponse {
            message: "Room deleted successfully".to_string(),
        }))
}

#[endpoint(tags("Building - Master - Room"), status_codes(200, 500))]
pub async fn option_select(
    req: &mut Request,
    depot: &mut Depot,
) -> Result<Json<Vec<OptionItem>>, StatusError> {
    let db = depot.get_typed::<DatabaseConnection>().map_err(|_| {
        StatusError::internal_server_error().brief("Database connection missing")
    })?;

    let payload: RoomOptionRequest = req
        .parse_json()
        .await
        .ok()
        .or_else(|| req.parse_queries().ok())
        .unwrap_or_default();

    let mut select = entity_mod::Entity::find().filter(entity_mod::Column::DeletedAt.is_null());

    if let Some(ref search) = payload.search {
        let search_trimmed = search.trim();
        if !search_trimmed.is_empty() {
            select = select.filter(entity_mod::Column::Name.contains(search_trimmed));
        }
    }

    if let Some(building_id) = payload.building_id {
        select = select.filter(entity_mod::Column::BuildingId.eq(building_id));
    }

    if let Some(unit_id) = payload.unit_id {
        select = select.filter(entity_mod::Column::UnitId.eq(unit_id));
    }

    let items = select
        .order_by_asc(entity_mod::Column::Name)
        .all(db)
        .await
        .map_err(|e| StatusError::internal_server_error().brief(e.to_string()))?;

    let data = items
        .into_iter()
        .map(|item| OptionItem {
            id: item.id,
            name: item.name,
        })
        .collect();

    Ok(Json(data))
}
