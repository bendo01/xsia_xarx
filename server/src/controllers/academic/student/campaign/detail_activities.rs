use std::collections::HashMap;
use chrono::Utc;
use salvo::prelude::*;
use sea_orm::{
    ActiveModelTrait, ColumnTrait, ConnectionTrait, DatabaseConnection, EntityTrait, IntoActiveModel,
    PaginatorTrait, QueryFilter, QueryOrder, QuerySelect, Set, TransactionTrait,
};
use uuid::Uuid;
use validator::Validate;

use crate::dtos::academic::student::campaign::detail_activities::{
    CreateDetailActivityRequest, DetailActivityQuery, DetailActivityResponse,
    PaginatedDetailActivityResponse, UpdateDetailActivityRequest, DetailActivityOptionRequest,
};
use crate::dtos::academic::campaign::transaction::grades::GradeResponse;
use crate::dtos::academic::course::master::courses::CourseResponse;
use crate::dtos::academic::campaign::transaction::teaches::TeachResponse;
use crate::dtos::academic::campaign::transaction::teach_lecturers::TeachLecturerResponse;
use crate::dtos::common::reference::{MessageResponse, OptionItem};
use crate::models::academic::student::campaign::detail_activities as entity_mod;
use crate::middleware::auth::auth_user_id;
use crate::services::auth::data_scope::DataScope;
use crate::services::class_lock::ensure_teach_open;
use crate::services::enrollment::{self, Candidate, Taken};
use crate::dtos::academic::student::campaign::detail_activities::{OfferingResponse, OfferingsResponse};
use crate::controllers::realtime::publish_event;
use crate::models::academic::campaign::transaction::teaches as teach_mod;
use crate::models::academic::student::campaign::student_activities as activity_mod;

/// Hard upper bound of credits (SKS) a student may take in one activity.
pub const MAX_ACTIVITY_CREDITS: f64 = 24.0;

/// Number of non-deleted enrollments for a class.
async fn enrolled_count<C: ConnectionTrait>(db: &C, teach_id: Uuid) -> Result<u64, StatusError> {
    entity_mod::Entity::find()
        .filter(entity_mod::Column::TeachId.eq(teach_id))
        .filter(entity_mod::Column::DeletedAt.is_null())
        .count(db)
        .await
        .map_err(|e| StatusError::internal_server_error().brief(e.to_string()))
}

/// Broadcast the new seat count of a class and a change notice for the student's plan.
async fn publish_enrollment_change(
    db: &DatabaseConnection,
    teach_id: Option<Uuid>,
    activity_id: Uuid,
    action: &str,
    detail_id: Uuid,
) {
    if let Some(teach_id) = teach_id {
        let max_member = teach_mod::Entity::find_by_id(teach_id)
            .one(db)
            .await
            .ok()
            .flatten()
            .and_then(|t| t.max_member);
        if let Ok(count) = enrolled_count(db, teach_id).await {
            publish_event(
                &format!("teach:{teach_id}"),
                serde_json::json!({
                    "type": "seat_changed",
                    "teach_id": teach_id,
                    "enrolled_count": count,
                    "max_member": max_member,
                }),
            );
        }
    }
    publish_event(
        &format!("activity:{activity_id}"),
        serde_json::json!({ "type": "detail_changed", "action": action, "detail_id": detail_id }),
    );
}

pub async fn load_relations_for_detail_activities(
    db: &DatabaseConnection,
    items: &[entity_mod::Model],
) -> Result<(
    HashMap<Uuid, GradeResponse>,
    HashMap<Uuid, CourseResponse>,
    HashMap<Uuid, TeachResponse>,
    HashMap<Uuid, Vec<TeachLecturerResponse>>,
    HashMap<Uuid, (String, String)>,
), StatusError> {
    let grade_ids: Vec<Uuid> = items.iter().filter_map(|i| i.grade_id).collect();
    let course_ids: Vec<Uuid> = items.iter().map(|i| i.course_id).collect();
    let teach_ids: Vec<Uuid> = items.iter().filter_map(|i| i.teach_id).collect();
    let activity_ids: Vec<Uuid> = items.iter().map(|i| i.activity_id).collect();

    let grades_map: HashMap<Uuid, GradeResponse> = if grade_ids.is_empty() {
        HashMap::new()
    } else {
        crate::models::academic::campaign::transaction::grades::Entity::find()
            .filter(crate::models::academic::campaign::transaction::grades::Column::Id.is_in(grade_ids))
            .filter(crate::models::academic::campaign::transaction::grades::Column::DeletedAt.is_null())
            .all(db)
            .await
            .map_err(|e| StatusError::internal_server_error().brief(e.to_string()))?
            .into_iter()
            .map(|g| (g.id, GradeResponse {
                id: g.id,
                code: g.code,
                alphabet_code: g.alphabet_code,
                name: g.name,
                grade: g.grade,
                minimum: g.minimum,
                maximum: g.maximum,
                start_date: g.start_date,
                end_date: g.end_date,
                unit_id: g.unit_id,
                created_at: g.created_at,
                updated_at: g.updated_at,
                deleted_at: g.deleted_at,
                sync_at: g.sync_at,
                created_by: g.created_by,
                updated_by: g.updated_by,
                feeder_id: g.feeder_id,
            }))
            .collect()
    };

    let courses_map: HashMap<Uuid, CourseResponse> = if course_ids.is_empty() {
        HashMap::new()
    } else {
        crate::models::academic::course::master::courses::Entity::find()
            .filter(crate::models::academic::course::master::courses::Column::Id.is_in(course_ids))
            .filter(crate::models::academic::course::master::courses::Column::DeletedAt.is_null())
            .all(db)
            .await
            .map_err(|e| StatusError::internal_server_error().brief(e.to_string()))?
            .into_iter()
            .map(|c| (c.id, CourseResponse {
                id: c.id,
                code: c.code,
                name: c.name,
                implementation_method: c.implementation_method,
                total_credit: c.total_credit,
                lecture_credit: c.lecture_credit,
                practice_credit: c.practice_credit,
                field_practice_credit: c.field_practice_credit,
                simulation_credit: c.simulation_credit,
                has_unit: c.has_unit,
                has_syllabus: c.has_syllabus,
                has_material: c.has_material,
                has_practice: c.has_practice,
                has_dictation: c.has_dictation,
                group_id: c.group_id,
                variety_id: c.variety_id,
                unit_id: c.unit_id,
                competence_id: c.competence_id,
                feeder_course_group_id: c.feeder_course_group_id,
                feeder_course_type_id: c.feeder_course_type_id,
                feeder_course_id: c.feeder_course_id,
                start_date: c.start_date,
                end_date: c.end_date,
                created_at: c.created_at,
                updated_at: c.updated_at,
                deleted_at: c.deleted_at,
                sync_at: c.sync_at,
                created_by: c.created_by,
                updated_by: c.updated_by,
            }))
            .collect()
    };

    let teaches_map: HashMap<Uuid, TeachResponse> = if teach_ids.is_empty() {
        HashMap::new()
    } else {
        crate::models::academic::campaign::transaction::teaches::Entity::find()
            .filter(crate::models::academic::campaign::transaction::teaches::Column::Id.is_in(teach_ids.clone()))
            .filter(crate::models::academic::campaign::transaction::teaches::Column::DeletedAt.is_null())
            .all(db)
            .await
            .map_err(|e| StatusError::internal_server_error().brief(e.to_string()))?
            .into_iter()
            .map(|t| (t.id, TeachResponse {
                id: t.id,
                name: t.name,
                class_code_id: t.class_code_id,
                course_id: t.course_id,
                activity_id: t.activity_id,
                description: t.description,
                start_date: t.start_date,
                end_date: t.end_date,
                practice_start_date: t.practice_start_date,
                practice_end_date: t.practice_end_date,
                curriculum_detail_id: t.curriculum_detail_id,
                teach_decree_id: t.teach_decree_id,
                is_lecturer_credit_sum_problem: t.is_lecturer_credit_sum_problem,
                is_lock: t.is_lock,
                encounter_category_id: t.encounter_category_id,
                scope_id: t.scope_id,
                created_at: t.created_at,
                updated_at: t.updated_at,
                deleted_at: t.deleted_at,
                sync_at: t.sync_at,
                created_by: t.created_by,
                updated_by: t.updated_by,
                max_member: t.max_member,
                feeder_id: t.feeder_id,
                enrolled_count: None,
                teach_evaluations: None,
                detail_activities: None,
                detail_activity_evaluation_components: None,
                course_evaluation_plannings: None,
                evaluation_types: None,
                class_code: None,
                course: None,
                activity: None,
                curriculum_detail: None,
                teach_decree: None,
                encounter_category: None,
                scope: None,
                teach_lecturers: None,
            }))
            .collect()
    };

    let teach_lecturers_map: HashMap<Uuid, Vec<TeachLecturerResponse>> = if teach_ids.is_empty() {
        HashMap::new()
    } else {
        let lecturers = crate::models::academic::campaign::transaction::teach_lecturers::Entity::find()
            .filter(crate::models::academic::campaign::transaction::teach_lecturers::Column::TeachId.is_in(teach_ids))
            .filter(crate::models::academic::campaign::transaction::teach_lecturers::Column::DeletedAt.is_null())
            .all(db)
            .await
            .map_err(|e| StatusError::internal_server_error().brief(e.to_string()))?;

        let lecturer_ids: Vec<Uuid> = lecturers.iter().map(|l| l.lecturer_id).collect();
        let lecturers_map: HashMap<Uuid, (Option<String>, Option<String>)> = if lecturer_ids.is_empty() {
            HashMap::new()
        } else {
            let lecturer_list = crate::models::academic::lecturer::master::lecturers::Entity::find()
                .filter(crate::models::academic::lecturer::master::lecturers::Column::Id.is_in(lecturer_ids))
                .filter(crate::models::academic::lecturer::master::lecturers::Column::DeletedAt.is_null())
                .all(db)
                .await
                .map_err(|e| StatusError::internal_server_error().brief(e.to_string()))?;

            let individual_ids: Vec<Uuid> = lecturer_list.iter().map(|l| l.individual_id).collect();
            let individuals_map: HashMap<Uuid, crate::models::person::master::individual::Model> = if individual_ids.is_empty() {
                HashMap::new()
            } else {
                crate::models::person::master::individual::Entity::find()
                    .filter(crate::models::person::master::individual::Column::Id.is_in(individual_ids))
                    .filter(crate::models::person::master::individual::Column::DeletedAt.is_null())
                    .all(db)
                    .await
                    .map_err(|e| StatusError::internal_server_error().brief(e.to_string()))?
                    .into_iter()
                    .map(|ind| (ind.id, ind))
                    .collect()
            };

            lecturer_list
                .into_iter()
                .map(|l| {
                    let mut name = None;
                    if let Some(ind) = individuals_map.get(&l.individual_id) {
                        let front = ind.front_title.as_deref().unwrap_or("").trim();
                        let last = ind.last_title.as_deref().unwrap_or("").trim();
                        let base_name = ind.name.trim();
                        let full = match (front.is_empty(), last.is_empty()) {
                            (true, true) => base_name.to_string(),
                            (false, true) => format!("{} {}", front, base_name),
                            (true, false) => format!("{}, {}", base_name, last),
                            (false, false) => format!("{} {}, {}", front, base_name, last),
                        };
                        if !full.is_empty() {
                            name = Some(full);
                        }
                    }
                    (l.id, (Some(l.code), name))
                })
                .collect()
        };

        let mut map: HashMap<Uuid, Vec<TeachLecturerResponse>> = HashMap::new();
        for item in lecturers {
            let lecturer_info = lecturers_map.get(&item.lecturer_id);
            let name = lecturer_info
                .and_then(|info| info.1.clone())
                .or_else(|| {
                    item.name
                        .filter(|s| !s.trim().is_empty() && !s.starts_with("DosenAktifitasPengajaran"))
                });
            let code = lecturer_info.and_then(|info| info.0.clone());
            map.entry(item.teach_id).or_default().push(TeachLecturerResponse {
                id: item.id,
                name,
                code,
                planning: item.planning,
                realization: item.realization,
                credit: item.credit,
                is_lecturer_home_base: item.is_lecturer_home_base,
                lecturer_id: item.lecturer_id,
                teach_id: item.teach_id,
                created_at: item.created_at,
                updated_at: item.updated_at,
                deleted_at: item.deleted_at,
                sync_at: item.sync_at,
                created_by: item.created_by,
                updated_by: item.updated_by,
                feeder_id: item.feeder_id,
                ..Default::default()
            });
        }
        map
    };

    let students_map: HashMap<Uuid, (String, String)> = if activity_ids.is_empty() {
        HashMap::new()
    } else {
        let sa_list = crate::models::academic::student::campaign::student_activities::Entity::find()
            .filter(crate::models::academic::student::campaign::student_activities::Column::Id.is_in(activity_ids))
            .filter(crate::models::academic::student::campaign::student_activities::Column::DeletedAt.is_null())
            .all(db)
            .await
            .unwrap_or_default();
        let student_ids: Vec<Uuid> = sa_list.iter().map(|sa| sa.student_id).collect();
        let st_list = if student_ids.is_empty() {
            vec![]
        } else {
            crate::models::academic::student::master::students::Entity::find()
                .filter(crate::models::academic::student::master::students::Column::Id.is_in(student_ids))
                .filter(crate::models::academic::student::master::students::Column::DeletedAt.is_null())
                .all(db)
                .await
                .unwrap_or_default()
        };
        let st_map: HashMap<Uuid, (String, String)> = st_list.into_iter().map(|s| (s.id, (s.name, s.code))).collect();
        let mut sa_map: HashMap<Uuid, (String, String)> = HashMap::new();
        for sa in sa_list {
            if let Some(info) = st_map.get(&sa.student_id) {
                sa_map.insert(sa.id, info.clone());
            }
        }
        sa_map
    };

    Ok((grades_map, courses_map, teaches_map, teach_lecturers_map, students_map))
}

pub fn map_model_to_response(
    item: entity_mod::Model,
    grades_map: &HashMap<Uuid, GradeResponse>,
    courses_map: &HashMap<Uuid, CourseResponse>,
    teaches_map: &HashMap<Uuid, TeachResponse>,
    teach_lecturers_map: &HashMap<Uuid, Vec<TeachLecturerResponse>>,
    students_map: &HashMap<Uuid, (String, String)>,
) -> DetailActivityResponse {
    let grade = item.grade_id.and_then(|gid| grades_map.get(&gid).cloned());
    let course = courses_map.get(&item.course_id).cloned();
    let mut teach = item.teach_id.and_then(|tid| teaches_map.get(&tid).cloned());
    let teach_lecturers = item.teach_id.and_then(|tid| teach_lecturers_map.get(&tid).cloned());
    if let Some(t) = teach.as_mut() {
        if t.teach_lecturers.is_none() {
            t.teach_lecturers = teach_lecturers.clone();
        }
        if t.course.is_none() {
            t.course = course.clone();
        }
    }
    let (student_name, student_nim) = students_map
        .get(&item.activity_id)
        .map(|(n, c)| (Some(n.clone()), Some(c.clone())))
        .unwrap_or((None, None));

    DetailActivityResponse {
        id: item.id,
        mark: item.mark,
        credit: item.credit,
        grade_id: item.grade_id,
        course_id: item.course_id,
        activity_id: item.activity_id,
        teach_id: item.teach_id,
        is_lock: item.is_lock,
        created_at: item.created_at,
        updated_at: item.updated_at,
        deleted_at: item.deleted_at,
        sync_at: item.sync_at,
        created_by: item.created_by,
        updated_by: item.updated_by,
        feeder_id: item.feeder_id,
        name: item.name,
        feeder_grade_id: item.feeder_grade_id,
        curiculum_detail_sequence: item.curiculum_detail_sequence,
        student_name,
        student_nim,
        grade,
        course,
        teach,
        teach_lecturers,
    }
}

#[endpoint(tags("Academic - Student - Campaign - DetailActivity"), status_codes(200, 500))]
pub async fn index(
    req: &mut Request,
    depot: &mut Depot,
) -> Result<Json<PaginatedDetailActivityResponse>, StatusError> {
    let db = depot.get_typed::<DatabaseConnection>().map_err(|_| {
        StatusError::internal_server_error().brief("Database connection missing")
    })?;
    let scope = DataScope::resolve(db, depot).await?;

    let query: DetailActivityQuery = req.parse_queries().unwrap_or_default();
    let page = query.page.unwrap_or(1);
    let page_size = query.page_size.unwrap_or(10);

    let mut select = scope.apply(entity_mod::Entity::find().filter(entity_mod::Column::DeletedAt.is_null()));

    if let Some(ref name) = query.name {
        select = select.filter(entity_mod::Column::Name.contains(name));
    }
    if let Some(activity_id) = query.activity_id {
        select = select.filter(entity_mod::Column::ActivityId.eq(activity_id));
    }
    if let Some(course_id) = query.course_id {
        select = select.filter(entity_mod::Column::CourseId.eq(course_id));
    }
    if let Some(teach_id) = query.teach_id {
        select = select.filter(entity_mod::Column::TeachId.eq(teach_id));
    }

    let paginator = select
        .order_by_asc(entity_mod::Column::Name)
        .paginate(db, page_size);

    let total = paginator.num_items().await.map_err(|e| StatusError::internal_server_error().brief(e.to_string()))?;
    let total_pages = (total as f64 / page_size as f64).ceil() as u64;

    let items = paginator.fetch_page(page.saturating_sub(1)).await.map_err(|e| StatusError::internal_server_error().brief(e.to_string()))?;

    let (grades_map, courses_map, teaches_map, teach_lecturers_map, students_map) =
        load_relations_for_detail_activities(db, &items).await?;

    let data = items.into_iter().map(|item| {
        map_model_to_response(item, &grades_map, &courses_map, &teaches_map, &teach_lecturers_map, &students_map)
    }).collect();

    Ok(Json(PaginatedDetailActivityResponse {
        data,
        total,
        page,
        page_size,
        total_pages,
    }))
}

#[endpoint(tags("Academic - Student - Campaign - DetailActivity"), status_codes(200, 400, 404, 500), parameters(("id" = uuid::Uuid, Path)))]
pub async fn show(
    req: &mut Request,
    depot: &mut Depot,
) -> Result<Json<DetailActivityResponse>, StatusError> {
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
        .ok_or_else(|| StatusError::not_found().brief("DetailActivity not found"))?;

    let (grades_map, courses_map, teaches_map, teach_lecturers_map, students_map) =
        load_relations_for_detail_activities(db, std::slice::from_ref(&item)).await?;

    Ok(Json(map_model_to_response(
        item,
        &grades_map,
        &courses_map,
        &teaches_map,
        &teach_lecturers_map,
        &students_map,
    )))
}

#[endpoint(tags("Academic - Student - Campaign - DetailActivity"), status_codes(200, 400, 500))]
pub async fn store(
        req: &mut Request,
        depot: &mut Depot,
) -> Result<Json<DetailActivityResponse>, StatusError> {
        let db = depot.get_typed::<DatabaseConnection>().map_err(|_| {
            StatusError::internal_server_error().brief("Database connection missing")
        })?;
        let scope = DataScope::resolve(db, depot).await?;

        let mut payload: CreateDetailActivityRequest = req.parse_json().await.map_err(|e| {
            StatusError::bad_request().brief(format!("Invalid JSON payload: {}", e))
        })?;

        payload.validate().map_err(|e| StatusError::bad_request().brief(e.to_string()))?;

        let now = Utc::now().naive_utc();
        let new_id = Uuid::new_v4();
        let payload_activity_id = payload.activity_id;
        let payload_course_id = payload.course_id;
        let payload_teach_id = payload.teach_id;

        let txn = db.begin().await.map_err(|e| StatusError::internal_server_error().brief(e.to_string()))?;

        // Lock the activity row so concurrent enrollments serialize.
        let activity = activity_mod::Entity::find_by_id(payload_activity_id)
            .lock_exclusive()
            .one(&txn)
            .await
            .map_err(|e| StatusError::internal_server_error().brief(e.to_string()))?
            .ok_or_else(|| StatusError::bad_request().brief("Activity not found"))?;
        if activity.is_lock.unwrap_or(false) {
            return Err(StatusError::conflict().brief("Activity is locked"));
        }
        // A class the study program has locked takes no more students.
        ensure_teach_open(&txn, &scope, payload_teach_id).await?;

        // A student only picks an offered class of the course; everything else is set by the server.
        if matches!(scope, DataScope::Student(_)) {
            scope.ensure_visible::<activity_mod::Entity, _>(&txn, activity.id).await?;
            let offered = enrollment::offered_classes(&txn, &activity)
                .await
                .map_err(|e| StatusError::internal_server_error().brief(e.to_string()))?;
            let (_, course) = offered
                .into_iter()
                .find(|(class, course)| Some(class.id) == payload_teach_id && course.id == payload_course_id)
                .ok_or_else(|| StatusError::conflict().brief("Class is not offered for this semester"))?;
            payload = enrollment::student_request(payload, &course.name, course.total_credit);
        }
        let payload_credit = payload.credit;

        let duplicate = entity_mod::Entity::find()
            .filter(entity_mod::Column::ActivityId.eq(payload_activity_id))
            .filter(entity_mod::Column::CourseId.eq(payload_course_id))
            .filter(entity_mod::Column::DeletedAt.is_null())
            .count(&txn)
            .await
            .map_err(|e| StatusError::internal_server_error().brief(e.to_string()))?;
        if duplicate > 0 {
            return Err(StatusError::conflict().brief("Course already taken in this activity"));
        }

        let taken: f64 = entity_mod::Entity::find()
            .filter(entity_mod::Column::ActivityId.eq(payload_activity_id))
            .filter(entity_mod::Column::DeletedAt.is_null())
            .all(&txn)
            .await
            .map_err(|e| StatusError::internal_server_error().brief(e.to_string()))?
            .iter()
            .map(|d| d.credit.unwrap_or(0.0))
            .sum();
        if taken + payload_credit.unwrap_or(0.0) > MAX_ACTIVITY_CREDITS {
            return Err(StatusError::conflict()
                .brief(format!("Total credits would exceed the maximum of {MAX_ACTIVITY_CREDITS}")));
        }

        if let Some(teach_id) = payload_teach_id {
            // Lock the class row so the seat count check is race-free.
            let teach = teach_mod::Entity::find_by_id(teach_id)
                .lock_exclusive()
                .one(&txn)
                .await
                .map_err(|e| StatusError::internal_server_error().brief(e.to_string()))?
                .ok_or_else(|| StatusError::bad_request().brief("Class not found"))?;
            if let Some(max) = teach.max_member {
                if enrolled_count(&txn, teach_id).await? >= max.max(0) as u64 {
                    return Err(StatusError::conflict().brief("Class is full"));
                }
            }
        }

        let active_model = entity_mod::ActiveModel {
            id: Set(new_id),
        mark: Set(payload.mark),
        credit: Set(payload.credit),
        grade_id: Set(payload.grade_id),
        course_id: Set(payload.course_id),
        activity_id: Set(payload.activity_id),
        teach_id: Set(payload.teach_id),
        is_lock: Set(payload.is_lock),
        created_at: Set(Some(now)),
        updated_at: Set(Some(now)),
        deleted_at: Set(None),
        sync_at: Set(None),
        created_by: Set(auth_user_id(depot)),
        updated_by: Set(auth_user_id(depot)),
        feeder_id: Set(payload.feeder_id),
        name: Set(payload.name),
        feeder_grade_id: Set(payload.feeder_grade_id),
        curiculum_detail_sequence: Set(payload.curiculum_detail_sequence),
    };

        let item = active_model.insert(&txn).await.map_err(|e| StatusError::internal_server_error().brief(e.to_string()))?;
        scope.ensure_visible::<entity_mod::Entity, _>(&txn, item.id).await?;
        txn.commit().await.map_err(|e| StatusError::internal_server_error().brief(e.to_string()))?;

        publish_enrollment_change(db, item.teach_id, item.activity_id, "created", item.id).await;

        let (grades_map, courses_map, teaches_map, teach_lecturers_map, students_map) =
            load_relations_for_detail_activities(db, std::slice::from_ref(&item)).await?;

        Ok(Json(map_model_to_response(
            item,
            &grades_map,
            &courses_map,
            &teaches_map,
            &teach_lecturers_map,
            &students_map,
        )))
}

#[endpoint(tags("Academic - Student - Campaign - DetailActivity"), status_codes(200, 400, 404, 500), parameters(("id" = uuid::Uuid, Path)))]
pub async fn update(
        req: &mut Request,
        depot: &mut Depot,
) -> Result<Json<DetailActivityResponse>, StatusError> {
        let db = depot.get_typed::<DatabaseConnection>().map_err(|_| {
            StatusError::internal_server_error().brief("Database connection missing")
        })?;
        let scope = DataScope::resolve(db, depot).await?;
        // Marks and grades live on this row: students may add or drop a course, never edit one.
        if matches!(scope, DataScope::Student(_)) {
            return Err(StatusError::forbidden().brief("Students cannot edit a course record"));
        }

        let id_str = req.param::<String>("id").ok_or_else(|| StatusError::bad_request().brief("Missing parameter id"))?;
        let id = Uuid::parse_str(&id_str).map_err(|_| StatusError::bad_request().brief("Invalid UUID format"))?;

        let payload: UpdateDetailActivityRequest = req.parse_json().await.map_err(|e| {
            StatusError::bad_request().brief(format!("Invalid JSON payload: {}", e))
        })?;

        payload.validate().map_err(|e| StatusError::bad_request().brief(e.to_string()))?;

        let existing = scope.apply(entity_mod::Entity::find_by_id(id))
            .filter(entity_mod::Column::DeletedAt.is_null())
            .one(db)
            .await
            .map_err(|e| StatusError::internal_server_error().brief(e.to_string()))?
            .ok_or_else(|| StatusError::not_found().brief("DetailActivity not found"))?;

        // A lecturer grades only rows of a class they teach (an adviser does not grade an advisee's other courses),
        // never changes a final grade and changes nothing but the grade.
        if matches!(scope, DataScope::Lecturer(_)) {
            crate::services::grading::ensure_lecturer_may_grade(db, &scope, &existing).await?;
        }
        if matches!(scope, DataScope::Lecturer(_)) && !lecturer_may_change(&payload) {
            return Err(StatusError::forbidden().brief("A lecturer may change only the mark and grade, or make the grade final"));
        }

        // Marks, grades and the course/class itself freeze with the class. Finalising a row
        // (`is_lock: true` alone) is not a content change and stays allowed.
        if update_changes_content(&payload) {
            ensure_teach_open(db, &scope, existing.teach_id).await?;
            ensure_teach_open(db, &scope, payload.teach_id).await?;
        }

        let now = Utc::now().naive_utc();
        let mut active_model = existing.into_active_model();

    if let Some(mark) = payload.mark {
            active_model.mark = Set(Some(mark));
        }
    if let Some(credit) = payload.credit {
            active_model.credit = Set(Some(credit));
        }
    if let Some(grade_id) = payload.grade_id {
            active_model.grade_id = Set(Some(grade_id));
        }
    if let Some(course_id) = payload.course_id {
            active_model.course_id = Set(course_id);
        }
    if let Some(activity_id) = payload.activity_id {
            active_model.activity_id = Set(activity_id);
        }
    if let Some(teach_id) = payload.teach_id {
            active_model.teach_id = Set(Some(teach_id));
        }
    if let Some(is_lock) = payload.is_lock {
            active_model.is_lock = Set(Some(is_lock));
        }
    if let Some(feeder_id) = payload.feeder_id {
            active_model.feeder_id = Set(Some(feeder_id));
        }
    if let Some(name) = payload.name {
            active_model.name = Set(Some(name));
        }
    if let Some(feeder_grade_id) = payload.feeder_grade_id {
            active_model.feeder_grade_id = Set(Some(feeder_grade_id));
        }
    if let Some(curiculum_detail_sequence) = payload.curiculum_detail_sequence {
            active_model.curiculum_detail_sequence = Set(Some(curiculum_detail_sequence));
        }
    active_model.updated_at = Set(Some(now));
    active_model.updated_by = Set(auth_user_id(depot));

        let txn = db.begin().await.map_err(|e| StatusError::internal_server_error().brief(e.to_string()))?;
        let item = active_model.update(&txn).await.map_err(|e| StatusError::internal_server_error().brief(e.to_string()))?;
        scope.ensure_visible::<entity_mod::Entity, _>(&txn, item.id).await?;
        txn.commit().await.map_err(|e| StatusError::internal_server_error().brief(e.to_string()))?;

        let (grades_map, courses_map, teaches_map, teach_lecturers_map, students_map) =
            load_relations_for_detail_activities(db, std::slice::from_ref(&item)).await?;

        Ok(Json(map_model_to_response(
            item,
            &grades_map,
            &courses_map,
            &teaches_map,
            &teach_lecturers_map,
            &students_map,
        )))
}
#[endpoint(tags("Academic - Student - Campaign - DetailActivity"), status_codes(200, 400, 404, 500), parameters(("id" = uuid::Uuid, Path)))]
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
            .ok_or_else(|| StatusError::not_found().brief("DetailActivity not found"))?;

        // Dropping a course from a locked class is refused too.
        ensure_teach_open(db, &scope, existing.teach_id).await?;

        // A student cannot change a semester that has been locked.
        if matches!(scope, DataScope::Student(_)) {
            let open = activity_mod::Entity::find_by_id(existing.activity_id)
                .one(db)
                .await
                .map_err(|e| StatusError::internal_server_error().brief(e.to_string()))?
                .is_some_and(|a| !a.is_lock.unwrap_or(false));
            if !open {
                return Err(StatusError::conflict().brief("Activity is locked"));
            }
        }

        let now = Utc::now().naive_utc();
        let (ex_teach_id, ex_activity_id, ex_id) = (existing.teach_id, existing.activity_id, existing.id);
        let mut active_model = existing.into_active_model();

        active_model.deleted_at = Set(Some(now));
        active_model.updated_at = Set(Some(now));
        active_model.updated_by = Set(auth_user_id(depot));

        active_model.update(db).await.map_err(|e| StatusError::internal_server_error().brief(e.to_string()))?;

        publish_enrollment_change(db, ex_teach_id, ex_activity_id, "deleted", ex_id).await;

        Ok(Json(MessageResponse {
            message: "DetailActivity deleted successfully".to_string(),
        }))
}

#[endpoint(tags("Academic - Student - Campaign - DetailActivity"), status_codes(200, 500))]
pub async fn option_select(
    req: &mut Request,
    depot: &mut Depot,
) -> Result<Json<Vec<OptionItem>>, StatusError> {
    let db = depot.get_typed::<DatabaseConnection>().map_err(|_| {
        StatusError::internal_server_error().brief("Database connection missing")
    })?;

    let payload: DetailActivityOptionRequest = req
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

    if let Some(activity_id) = payload.activity_id {
        select = select.filter(entity_mod::Column::ActivityId.eq(activity_id));
    }

    if let Some(course_id) = payload.course_id {
        select = select.filter(entity_mod::Column::CourseId.eq(course_id));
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
            name: item.name.unwrap_or_default(),
        })
        .collect();

    Ok(Json(data))
}

/// The classes a student may take in the semester `activity_id` (a `student_activities` id), with
/// the reason when one cannot be taken. `store` enforces the same rules.
#[endpoint(tags("Academic - Student - Campaign - DetailActivity"), status_codes(200, 400, 404, 500), parameters(("activity_id" = uuid::Uuid, Path)))]
pub async fn offerings(req: &mut Request, depot: &mut Depot) -> Result<Json<OfferingsResponse>, StatusError> {
    let db = depot.get_typed::<DatabaseConnection>().map_err(|_| {
        StatusError::internal_server_error().brief("Database connection missing")
    })?;
    let scope = DataScope::resolve(db, depot).await?;
    let id = req
        .param::<String>("activity_id")
        .and_then(|id| Uuid::parse_str(&id).ok())
        .ok_or_else(|| StatusError::bad_request().brief("Invalid UUID format"))?;
    let internal = |e: sea_orm::DbErr| StatusError::internal_server_error().brief(e.to_string());

    if !scope.is_visible::<activity_mod::Entity, _>(db, id).await? {
        return Err(StatusError::not_found().brief("StudentActivity not found"));
    }
    let activity = activity_mod::Entity::find_by_id(id)
        .filter(activity_mod::Column::DeletedAt.is_null())
        .one(db)
        .await
        .map_err(internal)?
        .ok_or_else(|| StatusError::not_found().brief("StudentActivity not found"))?;
    let locked = activity.is_lock.unwrap_or(false);

    let taken: Vec<Taken> = entity_mod::Entity::find()
        .filter(entity_mod::Column::ActivityId.eq(activity.id))
        .filter(entity_mod::Column::DeletedAt.is_null())
        .all(db)
        .await
        .map_err(internal)?
        .into_iter()
        .map(|d| Taken { teach_id: d.teach_id, course_id: d.course_id, credit: d.credit.unwrap_or(0.0) })
        .collect();

    let classes = enrollment::offered_classes(db, &activity).await.map_err(internal)?;
    let teach_ids: Vec<Uuid> = classes.iter().map(|(c, _)| c.id).collect();
    let details = class_details(db, &teach_ids, classes.iter().map(|(c, _)| c.class_code_id).collect()).await.map_err(internal)?;

    let mut rows = Vec::with_capacity(classes.len());
    for (class, course) in classes {
        let seats_taken = enrolled_count(db, class.id).await?;
        let candidate = Candidate {
            semester_locked: locked,
            class_locked: class.is_lock.unwrap_or(false),
            teach_id: class.id,
            course_id: course.id,
            credit: course.total_credit,
            seats_taken,
            max_member: class.max_member,
        };
        rows.push(OfferingResponse {
            teach_id: class.id,
            course_id: course.id,
            course_code: course.code,
            course_name: course.name,
            credits: course.total_credit,
            class_name: details.class_names.get(&class.class_code_id).cloned(),
            lecturers: details.lecturers.get(&class.id).cloned().unwrap_or_default(),
            schedules: details.schedules.get(&class.id).cloned().unwrap_or_default(),
            enrolled_count: seats_taken,
            max_member: class.max_member,
            block: enrollment::blocker(&candidate, &taken, MAX_ACTIVITY_CREDITS).map(|b| b.code().to_owned()),
        });
    }
    rows.sort_by(|a, b| (&a.course_code, &a.class_name, a.teach_id).cmp(&(&b.course_code, &b.class_name, b.teach_id)));

    Ok(Json(OfferingsResponse {
        activity_id: activity.id,
        locked,
        max_credits: MAX_ACTIVITY_CREDITS,
        credits_taken: taken.iter().map(|t| t.credit).sum(),
        offerings: rows,
    }))
}

/// Names shown next to each offered class, keyed by class code id or teach id
struct ClassDetails {
    class_names: HashMap<Uuid, String>,
    lecturers: HashMap<Uuid, Vec<String>>,
    schedules: HashMap<Uuid, Vec<String>>,
}

async fn class_details<C: ConnectionTrait>(db: &C, teach_ids: &[Uuid], class_code_ids: Vec<Uuid>) -> Result<ClassDetails, sea_orm::DbErr> {
    use crate::models::academic::campaign::transaction::{class_codes, schedules, teach_lecturers};
    use crate::models::academic::lecturer::master::lecturers;
    use crate::models::building::master::rooms;

    let class_names = class_codes::Entity::find()
        .filter(class_codes::Column::Id.is_in(class_code_ids))
        .filter(class_codes::Column::DeletedAt.is_null())
        .all(db)
        .await?
        .into_iter()
        .map(|c| (c.id, c.alphabet_code.filter(|a| !a.trim().is_empty()).unwrap_or(c.name)))
        .collect();

    let assigned = teach_lecturers::Entity::find()
        .filter(teach_lecturers::Column::TeachId.is_in(teach_ids.iter().copied()))
        .filter(teach_lecturers::Column::DeletedAt.is_null())
        .all(db)
        .await?;
    let people: HashMap<Uuid, String> = lecturers::Entity::find()
        .filter(lecturers::Column::Id.is_in(assigned.iter().map(|a| a.lecturer_id)))
        .filter(lecturers::Column::DeletedAt.is_null())
        .all(db)
        .await?
        .into_iter()
        .map(|l| {
            let label = match l.name {
                Some(name) => format!("{} - {name}", l.code),
                None => l.code,
            };
            (l.id, label)
        })
        .collect();
    let mut lecturers_of: HashMap<Uuid, Vec<String>> = HashMap::new();
    for a in assigned {
        if let Some(person) = people.get(&a.lecturer_id) {
            lecturers_of.entry(a.teach_id).or_default().push(person.clone());
        }
    }

    let meetings = schedules::Entity::find()
        .filter(schedules::Column::TeachId.is_in(teach_ids.iter().copied()))
        .filter(schedules::Column::DeletedAt.is_null())
        .all(db)
        .await?;
    let room_names: HashMap<Uuid, String> = rooms::Entity::find()
        .filter(rooms::Column::Id.is_in(meetings.iter().map(|m| m.room_id)))
        .all(db)
        .await?
        .into_iter()
        .map(|r| (r.id, r.name))
        .collect();
    let mut schedules_of: HashMap<Uuid, Vec<String>> = HashMap::new();
    for m in meetings {
        let time = format!("{}-{}", m.start_hour.format("%H:%M"), m.end_hour.format("%H:%M"));
        let label = match room_names.get(&m.room_id) {
            Some(room) => format!("{time} · {room}"),
            None => time,
        };
        schedules_of.entry(m.teach_id).or_default().push(label);
    }

    Ok(ClassDetails { class_names, lecturers: lecturers_of, schedules: schedules_of })
}

/// What a lecturer may send: the mark, the grade, and `is_lock: true` to make it final.
fn lecturer_may_change(p: &UpdateDetailActivityRequest) -> bool {
    p.credit.is_none()
        && p.course_id.is_none()
        && p.activity_id.is_none()
        && p.teach_id.is_none()
        && p.feeder_id.is_none()
        && p.name.is_none()
        && p.feeder_grade_id.is_none()
        && p.curiculum_detail_sequence.is_none()
        && p.is_lock != Some(false)
}

/// Does this update change what the row records (marks, grade, credit, course, class, names), as
/// opposed to only (un)locking it? Only content changes are frozen by the class lock.
fn update_changes_content(p: &UpdateDetailActivityRequest) -> bool {
    p.mark.is_some()
        || p.credit.is_some()
        || p.grade_id.is_some()
        || p.course_id.is_some()
        || p.activity_id.is_some()
        || p.teach_id.is_some()
        || p.feeder_id.is_some()
        || p.name.is_some()
        || p.feeder_grade_id.is_some()
        || p.curiculum_detail_sequence.is_some()
}

#[cfg(test)]
mod class_lock_tests {
    use super::*;

    fn only_lock() -> UpdateDetailActivityRequest {
        UpdateDetailActivityRequest {
            mark: None, credit: None, grade_id: None, course_id: None, activity_id: None, teach_id: None,
            is_lock: Some(true), feeder_id: None, name: None, feeder_grade_id: None, curiculum_detail_sequence: None,
        }
    }

    #[test]
    fn finalising_alone_is_not_a_content_change() {
        assert!(!update_changes_content(&only_lock()));
    }

    #[test]
    fn marks_grades_and_class_moves_are() {
        assert!(update_changes_content(&UpdateDetailActivityRequest { mark: Some(80.0), ..only_lock() }));
        assert!(update_changes_content(&UpdateDetailActivityRequest { grade_id: Some(Uuid::nil()), ..only_lock() }));
        assert!(update_changes_content(&UpdateDetailActivityRequest { teach_id: Some(Uuid::nil()), ..only_lock() }));
    }

    #[test]
    fn a_lecturer_changes_only_the_grade_and_never_reopens_it() {
        assert!(lecturer_may_change(&only_lock()));
        assert!(lecturer_may_change(&UpdateDetailActivityRequest { mark: Some(80.0), grade_id: Some(Uuid::nil()), is_lock: None, ..only_lock() }));
        assert!(!lecturer_may_change(&UpdateDetailActivityRequest { is_lock: Some(false), ..only_lock() }), "reopening");
        assert!(!lecturer_may_change(&UpdateDetailActivityRequest { credit: Some(6.0), ..only_lock() }));
        assert!(!lecturer_may_change(&UpdateDetailActivityRequest { teach_id: Some(Uuid::nil()), ..only_lock() }));
        assert!(!lecturer_may_change(&UpdateDetailActivityRequest { course_id: Some(Uuid::nil()), ..only_lock() }));
    }
}
