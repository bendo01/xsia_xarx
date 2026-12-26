use chrono::Utc;
use salvo::prelude::*;
use sea_orm::{
    ActiveModelTrait, ColumnTrait, DatabaseConnection, EntityTrait, IntoActiveModel,
    ModelTrait, PaginatorTrait, QueryFilter, QueryOrder, Set,
};
use uuid::Uuid;
use validator::Validate;

use crate::dtos::academic::course::master::curriculums::{
    CreateCurriculumRequest, CurriculumQuery, CurriculumResponse, PaginatedCurriculumResponse,
    UpdateCurriculumRequest, CurriculumOptionRequest,
};
use crate::dtos::common::reference::{MessageResponse, OptionItem};
use crate::models::academic::course::master::curriculums as entity_mod;
use crate::middleware::auth::auth_user_id;

#[endpoint(tags("Academic - Course - Master - Curriculum"), status_codes(200, 500))]
pub async fn index(
    req: &mut Request,
    depot: &mut Depot,
) -> Result<Json<PaginatedCurriculumResponse>, StatusError> {
    let db = depot.get_typed::<DatabaseConnection>().map_err(|_| {
        StatusError::internal_server_error().brief("Database connection missing")
    })?;

    let query: CurriculumQuery = req.parse_queries().unwrap_or_default();
    let page = query.page.unwrap_or(1);
    let page_size = query.page_size.unwrap_or(10);

    let mut select = entity_mod::Entity::find().filter(entity_mod::Column::DeletedAt.is_null());

    if let Some(ref search) = query.search {
        if !search.trim().is_empty() {
            let s = search.trim();
            select = select.filter(entity_mod::Column::Name.contains(s));
        }
    } else if let Some(ref name) = query.name {
        select = select.filter(entity_mod::Column::Name.contains(name));
    }

    if let Some(unit_id) = query.unit_id {
        select = select.filter(entity_mod::Column::UnitId.eq(unit_id));
    }

    let _sort_by = query.sort_by.as_deref().unwrap_or("name");
    let sort_dir = query.sort_dir.as_deref().unwrap_or("asc");
    let is_desc = sort_dir.eq_ignore_ascii_case("desc");

    select = if is_desc {
        select.order_by_desc(entity_mod::Column::Name)
    } else {
        select.order_by_asc(entity_mod::Column::Name)
    };

    let paginator = select.paginate(db, page_size);

    let total = paginator.num_items().await.map_err(|e| StatusError::internal_server_error().brief(e.to_string()))?;
    let total_pages = (total as f64 / page_size as f64).ceil() as u64;

    let items = paginator.fetch_page(page.saturating_sub(1)).await.map_err(|e| StatusError::internal_server_error().brief(e.to_string()))?;

    let data = items.into_iter().map(|item| CurriculumResponse {
            id: item.id,
            name: item.name.clone(),
            unit_id: item.unit_id,
            academic_year_id: item.academic_year_id,
            curriculum_type_id: item.curriculum_type_id,
            total_credit: item.total_credit,
            mandatory_course_credit: item.mandatory_course_credit,
            optional_course_credit: item.optional_course_credit,
            feeder_id: item.feeder_id,
            created_at: item.created_at,
            updated_at: item.updated_at,
            deleted_at: item.deleted_at,
            sync_at: item.sync_at,
            created_by: item.created_by,
            updated_by: item.updated_by,
            start_date: item.start_date,
            end_date: item.end_date,
            is_active: item.is_active,
            unit: None,
            academic_year: None,
            curriculum_type: None,
            curriculum_details: None,
            recognitions: None,
            students: None,
    }).collect();

    Ok(Json(PaginatedCurriculumResponse {
        data,
        total,
        page,
        page_size,
        total_pages,
    }))
}

#[endpoint(tags("Academic - Course - Master - Curriculum"), status_codes(200, 400, 404, 500), parameters(("id" = uuid::Uuid, Path)))]
pub async fn show(
    req: &mut Request,
    depot: &mut Depot,
) -> Result<Json<CurriculumResponse>, StatusError> {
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
        .ok_or_else(|| StatusError::not_found().brief("Curriculum not found"))?;

    let unit = item.find_related(crate::models::institution::master::units::Entity).into_json().one(db).await.unwrap_or_default();
    let academic_year = item.find_related(crate::models::academic::general::reference::academic_years::Entity).into_json().one(db).await.unwrap_or_default();
    let curriculum_type = item.find_related(crate::models::academic::course::reference::curriculum_types::Entity).into_json().one(db).await.unwrap_or_default();
    
    let mut curriculum_details = item.find_related(crate::models::academic::course::master::curriculum_details::Entity).into_json().all(db).await.unwrap_or_default();

    let mut course_ids = Vec::new();
    for detail in &curriculum_details {
        if let Some(id_val) = detail.get("course_id")
            && let Some(id_str) = id_val.as_str()
                && let Ok(id) = uuid::Uuid::parse_str(id_str) {
                    course_ids.push(id);
                }
    }
    course_ids.sort();
    course_ids.dedup();

    let courses_json = if !course_ids.is_empty() {
        crate::models::academic::course::master::courses::Entity::find()
            .filter(crate::models::academic::course::master::courses::Column::Id.is_in(course_ids))
            .into_json()
            .all(db)
            .await
            .unwrap_or_default()
    } else {
        Vec::new()
    };

    let mut group_ids = Vec::new();
    let mut variety_ids = Vec::new();
    let mut unit_ids = Vec::new();
    let mut competence_ids = Vec::new();

    for course in &courses_json {
        if let Some(id_str) = course.get("group_id").and_then(|v| v.as_str())
            && let Ok(id) = uuid::Uuid::parse_str(id_str) { group_ids.push(id); }
        if let Some(id_str) = course.get("variety_id").and_then(|v| v.as_str())
            && let Ok(id) = uuid::Uuid::parse_str(id_str) { variety_ids.push(id); }
        if let Some(id_str) = course.get("unit_id").and_then(|v| v.as_str())
            && let Ok(id) = uuid::Uuid::parse_str(id_str) { unit_ids.push(id); }
        if let Some(id_str) = course.get("competence_id").and_then(|v| v.as_str())
            && let Ok(id) = uuid::Uuid::parse_str(id_str) { competence_ids.push(id); }
    }
    
    group_ids.sort(); group_ids.dedup();
    variety_ids.sort(); variety_ids.dedup();
    unit_ids.sort(); unit_ids.dedup();
    competence_ids.sort(); competence_ids.dedup();

    let groups = if !group_ids.is_empty() {
        crate::models::academic::course::reference::groups::Entity::find()
            .filter(crate::models::academic::course::reference::groups::Column::Id.is_in(group_ids))
            .into_json().all(db).await.unwrap_or_default()
    } else { Vec::new() };

    let varieties = if !variety_ids.is_empty() {
        crate::models::academic::course::reference::varieties::Entity::find()
            .filter(crate::models::academic::course::reference::varieties::Column::Id.is_in(variety_ids))
            .into_json().all(db).await.unwrap_or_default()
    } else { Vec::new() };

    let units = if !unit_ids.is_empty() {
        crate::models::institution::master::units::Entity::find()
            .filter(crate::models::institution::master::units::Column::Id.is_in(unit_ids))
            .into_json().all(db).await.unwrap_or_default()
    } else { Vec::new() };

    let competences = if !competence_ids.is_empty() {
        crate::models::academic::course::reference::competences::Entity::find()
            .filter(crate::models::academic::course::reference::competences::Column::Id.is_in(competence_ids))
            .into_json().all(db).await.unwrap_or_default()
    } else { Vec::new() };

    fn to_map(vec: Vec<serde_json::Value>) -> std::collections::HashMap<String, serde_json::Value> {
        let mut map = std::collections::HashMap::new();
        for v in vec {
            if let Some(id) = v.get("id").and_then(|i| i.as_str()) {
                map.insert(id.to_string(), v);
            }
        }
        map
    }

    let groups_map = to_map(groups);
    let varieties_map = to_map(varieties);
    let units_map = to_map(units);
    let competences_map = to_map(competences);

    let mut courses_map = std::collections::HashMap::new();
    for mut course in courses_json {
        let group_id = course.get("group_id").and_then(|v| v.as_str()).unwrap_or_default().to_string();
        course.as_object_mut().unwrap().insert("group".to_string(), groups_map.get(&group_id).cloned().unwrap_or(serde_json::Value::Null));

        let variety_id = course.get("variety_id").and_then(|v| v.as_str()).unwrap_or_default().to_string();
        course.as_object_mut().unwrap().insert("variety".to_string(), varieties_map.get(&variety_id).cloned().unwrap_or(serde_json::Value::Null));

        let unit_id = course.get("unit_id").and_then(|v| v.as_str()).unwrap_or_default().to_string();
        course.as_object_mut().unwrap().insert("unit".to_string(), units_map.get(&unit_id).cloned().unwrap_or(serde_json::Value::Null));

        let competence_id = course.get("competence_id").and_then(|v| v.as_str()).unwrap_or_default().to_string();
        course.as_object_mut().unwrap().insert("competence".to_string(), competences_map.get(&competence_id).cloned().unwrap_or(serde_json::Value::Null));

        if let Some(id) = course.get("id").and_then(|i| i.as_str()) {
            courses_map.insert(id.to_string(), course);
        }
    }

    for detail in &mut curriculum_details {
        let course_id = detail.get("course_id").and_then(|v| v.as_str()).unwrap_or_default().to_string();
        if let Some(obj) = detail.as_object_mut() {
            obj.insert("course".to_string(), courses_map.get(&course_id).cloned().unwrap_or(serde_json::Value::Null));
        }
    }

    Ok(Json(CurriculumResponse {
            id: item.id,
            name: item.name.clone(),
            unit_id: item.unit_id,
            academic_year_id: item.academic_year_id,
            curriculum_type_id: item.curriculum_type_id,
            total_credit: item.total_credit,
            mandatory_course_credit: item.mandatory_course_credit,
            optional_course_credit: item.optional_course_credit,
            feeder_id: item.feeder_id,
            created_at: item.created_at,
            updated_at: item.updated_at,
            deleted_at: item.deleted_at,
            sync_at: item.sync_at,
            created_by: item.created_by,
            updated_by: item.updated_by,
            start_date: item.start_date,
            end_date: item.end_date,
            is_active: item.is_active,
            unit,
            academic_year,
            curriculum_type,
            curriculum_details: Some(serde_json::json!(curriculum_details)),
            recognitions: None,
            students: None,
    }))
}

#[endpoint(tags("Academic - Course - Master - Curriculum"), status_codes(200, 400, 500))]
pub async fn store(
        req: &mut Request,
        depot: &mut Depot,
) -> Result<Json<CurriculumResponse>, StatusError> {
        let db = depot.get_typed::<DatabaseConnection>().map_err(|_| {
            StatusError::internal_server_error().brief("Database connection missing")
        })?;

        let payload: CreateCurriculumRequest = req.parse_json().await.map_err(|e| {
            StatusError::bad_request().brief(format!("Invalid JSON payload: {}", e))
        })?;

        payload.validate().map_err(|e| StatusError::bad_request().brief(e.to_string()))?;

        let now = Utc::now().naive_utc();
        let new_id = Uuid::new_v4();

        let active_model = entity_mod::ActiveModel {
            id: Set(new_id),
        name: Set(payload.name),
        unit_id: Set(payload.unit_id),
        academic_year_id: Set(payload.academic_year_id),
        curriculum_type_id: Set(payload.curriculum_type_id),
        total_credit: Set(payload.total_credit),
        mandatory_course_credit: Set(payload.mandatory_course_credit),
        optional_course_credit: Set(payload.optional_course_credit),
        feeder_id: Set(payload.feeder_id),
        created_at: Set(Some(now)),
        updated_at: Set(Some(now)),
        deleted_at: Set(None),
        sync_at: Set(None),
        created_by: Set(auth_user_id(depot)),
        updated_by: Set(auth_user_id(depot)),
        start_date: Set(payload.start_date),
        end_date: Set(payload.end_date),
        is_active: Set(payload.is_active),
    };

        let item = active_model.insert(db).await.map_err(|e| StatusError::internal_server_error().brief(e.to_string()))?;

        Ok(Json(CurriculumResponse {
            id: item.id,
            name: item.name.clone(),
            unit_id: item.unit_id,
            academic_year_id: item.academic_year_id,
            curriculum_type_id: item.curriculum_type_id,
            total_credit: item.total_credit,
            mandatory_course_credit: item.mandatory_course_credit,
            optional_course_credit: item.optional_course_credit,
            feeder_id: item.feeder_id,
            created_at: item.created_at,
            updated_at: item.updated_at,
            deleted_at: item.deleted_at,
            sync_at: item.sync_at,
            created_by: item.created_by,
            updated_by: item.updated_by,
            start_date: item.start_date,
            end_date: item.end_date,
            is_active: item.is_active,
            unit: None,
            academic_year: None,
            curriculum_type: None,
            curriculum_details: None,
            recognitions: None,
            students: None,
        }))
}

#[endpoint(tags("Academic - Course - Master - Curriculum"), status_codes(200, 400, 404, 500), parameters(("id" = uuid::Uuid, Path)))]
pub async fn update(
        req: &mut Request,
        depot: &mut Depot,
) -> Result<Json<CurriculumResponse>, StatusError> {
        let db = depot.get_typed::<DatabaseConnection>().map_err(|_| {
            StatusError::internal_server_error().brief("Database connection missing")
        })?;

        let id_str = req.param::<String>("id").ok_or_else(|| StatusError::bad_request().brief("Missing parameter id"))?;
        let id = Uuid::parse_str(&id_str).map_err(|_| StatusError::bad_request().brief("Invalid UUID format"))?;

        let payload: UpdateCurriculumRequest = req.parse_json().await.map_err(|e| {
            StatusError::bad_request().brief(format!("Invalid JSON payload: {}", e))
        })?;

        payload.validate().map_err(|e| StatusError::bad_request().brief(e.to_string()))?;

        let existing = entity_mod::Entity::find_by_id(id)
            .filter(entity_mod::Column::DeletedAt.is_null())
            .one(db)
            .await
            .map_err(|e| StatusError::internal_server_error().brief(e.to_string()))?
            .ok_or_else(|| StatusError::not_found().brief("Curriculum not found"))?;

        let now = Utc::now().naive_utc();
        let mut active_model = existing.into_active_model();

    if let Some(name) = payload.name {
            active_model.name = Set(name);
        }
    if let Some(unit_id) = payload.unit_id {
            active_model.unit_id = Set(unit_id);
        }
    if let Some(academic_year_id) = payload.academic_year_id {
            active_model.academic_year_id = Set(academic_year_id);
        }
    if let Some(curriculum_type_id) = payload.curriculum_type_id {
            active_model.curriculum_type_id = Set(curriculum_type_id);
        }
    if let Some(total_credit) = payload.total_credit {
            active_model.total_credit = Set(Some(total_credit));
        }
    if let Some(mandatory_course_credit) = payload.mandatory_course_credit {
            active_model.mandatory_course_credit = Set(Some(mandatory_course_credit));
        }
    if let Some(optional_course_credit) = payload.optional_course_credit {
            active_model.optional_course_credit = Set(Some(optional_course_credit));
        }
    if let Some(feeder_id) = payload.feeder_id {
            active_model.feeder_id = Set(Some(feeder_id));
        }
    if let Some(start_date) = payload.start_date {
            active_model.start_date = Set(Some(start_date));
        }
    if let Some(end_date) = payload.end_date {
            active_model.end_date = Set(Some(end_date));
        }
    if let Some(is_active) = payload.is_active {
            active_model.is_active = Set(is_active);
        }
    active_model.updated_at = Set(Some(now));
    active_model.updated_by = Set(auth_user_id(depot));

        let item = active_model.update(db).await.map_err(|e| StatusError::internal_server_error().brief(e.to_string()))?;

        Ok(Json(CurriculumResponse {
            id: item.id,
            name: item.name.clone(),
            unit_id: item.unit_id,
            academic_year_id: item.academic_year_id,
            curriculum_type_id: item.curriculum_type_id,
            total_credit: item.total_credit,
            mandatory_course_credit: item.mandatory_course_credit,
            optional_course_credit: item.optional_course_credit,
            feeder_id: item.feeder_id,
            created_at: item.created_at,
            updated_at: item.updated_at,
            deleted_at: item.deleted_at,
            sync_at: item.sync_at,
            created_by: item.created_by,
            updated_by: item.updated_by,
            start_date: item.start_date,
            end_date: item.end_date,
            is_active: item.is_active,
            unit: None,
            academic_year: None,
            curriculum_type: None,
            curriculum_details: None,
            recognitions: None,
            students: None,
        }))
}
#[endpoint(tags("Academic - Course - Master - Curriculum"), status_codes(200, 400, 404, 500), parameters(("id" = uuid::Uuid, Path)))]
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
            .ok_or_else(|| StatusError::not_found().brief("Curriculum not found"))?;

        let now = Utc::now().naive_utc();
        let mut active_model = existing.into_active_model();

        active_model.deleted_at = Set(Some(now));
        active_model.updated_at = Set(Some(now));
        active_model.updated_by = Set(auth_user_id(depot));

        active_model.update(db).await.map_err(|e| StatusError::internal_server_error().brief(e.to_string()))?;

        Ok(Json(MessageResponse {
            message: "Curriculum deleted successfully".to_string(),
        }))
}

#[endpoint(tags("Academic - Course - Master - Curriculum"), status_codes(200, 400, 500), parameters(("unit_id" = uuid::Uuid, Path)))]
pub async fn get_curriculums_by_unit(
    req: &mut Request,
    depot: &mut Depot,
) -> Result<Json<Vec<CurriculumResponse>>, StatusError> {
    let db = depot.get_typed::<DatabaseConnection>().map_err(|_| {
        StatusError::internal_server_error().brief("Database connection missing")
    })?;

    let id_str = req
        .param::<String>("unit_id")
        .or_else(|| req.param::<String>("id"))
        .or_else(|| req.query::<String>("unit_id"))
        .ok_or_else(|| StatusError::bad_request().brief("Missing parameter unit_id"))?;

    let unit_id = Uuid::parse_str(&id_str)
        .map_err(|_| StatusError::bad_request().brief("Invalid UUID format"))?;

    let data = crate::dtos::academic::course::master::curriculums::list_curriculums_by_unit(db, unit_id)
        .await
        .map_err(|e| StatusError::internal_server_error().brief(e.to_string()))?;

    Ok(Json(data))
}

#[endpoint(tags("Academic - Course - Master - Curriculum"), status_codes(200, 500))]
pub async fn option_select(
    req: &mut Request,
    depot: &mut Depot,
) -> Result<Json<Vec<OptionItem>>, StatusError> {
    let db = depot.get_typed::<DatabaseConnection>().map_err(|_| {
        StatusError::internal_server_error().brief("Database connection missing")
    })?;

    let payload: CurriculumOptionRequest = req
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

    if let Some(unit_id) = payload.unit_id {
        select = select.filter(entity_mod::Column::UnitId.eq(unit_id));
    }

    if let Some(academic_year_id) = payload.academic_year_id {
        select = select.filter(entity_mod::Column::AcademicYearId.eq(academic_year_id));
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
