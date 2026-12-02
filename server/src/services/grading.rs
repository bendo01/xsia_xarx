//! Grading a class: who may grade it, how marks become a final mark and a grade, and the grade sheet.
//!
//! The rules follow `web_app/src/lib/grading.ts` and `web_app/src/server/grading.ts`; here the server is the authority,
//! so a client cannot grade another lecturer's class, change a final grade or send a final mark that does not follow
//! from the component marks.

use std::collections::HashMap;

use chrono::Utc;
use salvo::prelude::*;
use sea_orm::{ActiveModelTrait, ColumnTrait, ConnectionTrait, EntityTrait, IntoActiveModel, QueryFilter, QueryOrder, Set};
use uuid::Uuid;

use crate::dtos::academic::campaign::transaction::grade_sheet::{
    ComponentMark, GradeSheetResponse, SheetEvaluation, SheetGrade, SheetRow, SheetRowInput,
};
use crate::models::academic::campaign::transaction::{activities, class_codes, grades, teach_evaluations, teaches};
use crate::models::academic::course::master::{course_evaluation_plannings, courses};
use crate::models::academic::general::reference::academic_years;
use crate::models::academic::student::campaign::{detail_activities, detail_activity_evaluation_components as components, student_activities};
use crate::models::academic::student::master::students;
use crate::services::auth::data_scope::DataScope;

// ── Rules ────────────────────────────────────────────────────────────────────

pub fn clamp_mark(mark: f64) -> f64 {
    if mark.is_nan() { 0.0 } else { mark.clamp(0.0, 100.0) }
}

fn round2(n: f64) -> f64 {
    (n * 100.0).round() / 100.0
}

/// Weighted final mark (0 to 100): the sum of mark × weight / 100 over the components.
pub fn final_mark(marks: &HashMap<Uuid, f64>, evaluations: &[SheetEvaluation]) -> f64 {
    round2(evaluations.iter().map(|e| clamp_mark(marks.get(&e.id).copied().unwrap_or(0.0)) * e.weight / 100.0).sum::<f64>() + 0.0)
}

/// The scale row a mark falls into. In a gap between ranges the mark takes the highest row whose minimum it reaches;
/// below the whole scale, the lowest row.
pub fn grade_for_mark(mark: f64, scale: &[SheetGrade]) -> Option<&SheetGrade> {
    if let Some(hit) = scale.iter().find(|g| mark >= g.minimum && mark <= g.maximum) {
        return Some(hit);
    }
    let mut sorted: Vec<&SheetGrade> = scale.iter().collect();
    sorted.sort_by(|a, b| a.minimum.total_cmp(&b.minimum));
    sorted.iter().rev().find(|g| mark >= g.minimum).or(sorted.first()).copied()
}

pub fn total_weight(evaluations: &[SheetEvaluation]) -> f64 {
    evaluations.iter().map(|e| e.weight).sum::<f64>() + 0.0
}

/// A class can be finalised only when its weights add up to 100
pub fn weights_valid(evaluations: &[SheetEvaluation]) -> bool {
    total_weight(evaluations).round() == 100.0
}

/// Components a class gets when it has none and its course plans none
pub const DEFAULT_COMPONENTS: [(&str, f64); 5] =
    [("Tugas", 20.0), ("Kuis", 10.0), ("Kehadiran & Partisipasi", 10.0), ("UTS", 30.0), ("UAS", 30.0)];

// ── Who may grade ───────────────────────────────────────────────────────────

fn internal(e: sea_orm::DbErr) -> StatusError {
    StatusError::internal_server_error().brief(e.to_string())
}

/// The class, when the caller may grade it: a lecturer their own classes, staff the classes of their units,
/// administrators every class. Students never. Anything else is "not found".
pub async fn grading_class<C: ConnectionTrait>(db: &C, scope: &DataScope, teach_id: Uuid) -> Result<teaches::Model, StatusError> {
    if matches!(scope, DataScope::Student(_)) {
        return Err(StatusError::forbidden().brief("Students cannot grade"));
    }
    scope
        .apply(teaches::Entity::find_by_id(teach_id))
        .filter(teaches::Column::DeletedAt.is_null())
        .one(db)
        .await
        .map_err(internal)?
        .ok_or_else(|| StatusError::not_found().brief("Teach not found"))
}

/// For a lecturer, a course row may be graded only in a class they teach (not every course of an advisee) and only
/// while it is not final. Other scopes are left to their existing checks.
pub async fn ensure_lecturer_may_grade<C: ConnectionTrait>(db: &C, scope: &DataScope, row: &detail_activities::Model) -> Result<(), StatusError> {
    if !matches!(scope, DataScope::Lecturer(_)) {
        return Ok(());
    }
    let Some(teach_id) = row.teach_id else {
        return Err(StatusError::forbidden().brief("Only the lecturer of the class may grade it"));
    };
    if grading_class(db, scope, teach_id).await.is_err() {
        return Err(StatusError::forbidden().brief("Only the lecturer of the class may grade it"));
    }
    if row.is_lock.unwrap_or(false) {
        return Err(StatusError::conflict().brief("The grade is final"));
    }
    Ok(())
}

/// [`ensure_lecturer_may_grade`] for the course row `detail_activity_id`
pub async fn ensure_lecturer_may_grade_row<C: ConnectionTrait>(db: &C, scope: &DataScope, detail_activity_id: Uuid) -> Result<(), StatusError> {
    if !matches!(scope, DataScope::Lecturer(_)) {
        return Ok(());
    }
    let row = detail_activities::Entity::find_by_id(detail_activity_id)
        .filter(detail_activities::Column::DeletedAt.is_null())
        .one(db)
        .await
        .map_err(internal)?
        .ok_or_else(|| StatusError::forbidden().brief("Only the lecturer of the class may grade it"))?;
    ensure_lecturer_may_grade(db, scope, &row).await
}

/// Components may change only while no grade of the class is final (for a lecturer; staff may correct them).
pub async fn ensure_components_editable<C: ConnectionTrait>(db: &C, scope: &DataScope, teach_id: Option<Uuid>) -> Result<(), StatusError> {
    let lecturer = matches!(scope, DataScope::Lecturer(_));
    let Some(teach_id) = teach_id else {
        return if lecturer || matches!(scope, DataScope::Student(_)) {
            Err(StatusError::forbidden().brief("A component needs its class"))
        } else {
            Ok(())
        };
    };
    grading_class(db, scope, teach_id).await?;
    if lecturer && any_final(db, teach_id).await? {
        return Err(StatusError::conflict().brief("Grades of this class are final"));
    }
    Ok(())
}

async fn any_final<C: ConnectionTrait>(db: &C, teach_id: Uuid) -> Result<bool, StatusError> {
    Ok(detail_activities::Entity::find()
        .filter(detail_activities::Column::TeachId.eq(teach_id))
        .filter(detail_activities::Column::DeletedAt.is_null())
        .filter(detail_activities::Column::IsLock.eq(true))
        .one(db)
        .await
        .map_err(internal)?
        .is_some())
}

// ── The sheet ───────────────────────────────────────────────────────────────

async fn evaluations_of<C: ConnectionTrait>(db: &C, teach_id: Uuid) -> Result<Vec<SheetEvaluation>, StatusError> {
    Ok(teach_evaluations::Entity::find()
        .filter(teach_evaluations::Column::TeachId.eq(teach_id))
        .filter(teach_evaluations::Column::DeletedAt.is_null())
        .order_by_asc(teach_evaluations::Column::Thread)
        .all(db)
        .await
        .map_err(internal)?
        .into_iter()
        .map(|e| SheetEvaluation {
            id: e.id,
            name: e.name.unwrap_or_default(),
            weight: e.evaluation_weight.map_or(0.0, f64::from),
            thread: e.thread.unwrap_or(0),
        })
        .collect())
}

/// The grade scale of the class's unit: its activity's unit, otherwise its class code's, otherwise its course's
async fn scale_of<C: ConnectionTrait>(db: &C, teach: &teaches::Model, course: Option<&courses::Model>) -> Result<Vec<SheetGrade>, StatusError> {
    let mut unit = None;
    if let Some(activity_id) = teach.activity_id {
        unit = activities::Entity::find_by_id(activity_id).one(db).await.map_err(internal)?.map(|a| a.unit_id);
    }
    if unit.is_none_or(|u| u.is_nil()) {
        unit = class_codes::Entity::find_by_id(teach.class_code_id).one(db).await.map_err(internal)?.and_then(|c| c.unit_id);
    }
    if unit.is_none_or(|u| u.is_nil()) {
        unit = course.map(|c| c.unit_id);
    }
    let Some(unit) = unit.filter(|u| !u.is_nil()) else { return Ok(Vec::new()) };
    let mut scale: Vec<SheetGrade> = grades::Entity::find()
        .filter(grades::Column::UnitId.eq(unit))
        .filter(grades::Column::EndDate.is_null())
        .filter(grades::Column::DeletedAt.is_null())
        .all(db)
        .await
        .map_err(internal)?
        .into_iter()
        .map(|g| SheetGrade { id: g.id, alphabet_code: g.alphabet_code, name: g.name, grade: g.grade, minimum: g.minimum, maximum: g.maximum })
        .collect();
    scale.sort_by(|a, b| b.grade.total_cmp(&a.grade).then(b.minimum.total_cmp(&a.minimum)));
    Ok(scale)
}

async fn rows_of<C: ConnectionTrait>(db: &C, teach_id: Uuid) -> Result<Vec<detail_activities::Model>, StatusError> {
    detail_activities::Entity::find()
        .filter(detail_activities::Column::TeachId.eq(teach_id))
        .filter(detail_activities::Column::DeletedAt.is_null())
        .all(db)
        .await
        .map_err(internal)
}

/// Stored component marks, by course row and component
async fn component_marks<C: ConnectionTrait>(db: &C, row_ids: &[Uuid]) -> Result<HashMap<(Uuid, Uuid), components::Model>, StatusError> {
    Ok(components::Entity::find()
        .filter(components::Column::DetailActivityId.is_in(row_ids.iter().copied()))
        .filter(components::Column::DeletedAt.is_null())
        .all(db)
        .await
        .map_err(internal)?
        .into_iter()
        .map(|c| ((c.detail_activity_id, c.course_evaluation_planning_id), c))
        .collect())
}

/// Student code and name of each course row
async fn students_of<C: ConnectionTrait>(db: &C, rows: &[detail_activities::Model]) -> Result<HashMap<Uuid, (String, String)>, StatusError> {
    let semesters = student_activities::Entity::find()
        .filter(student_activities::Column::Id.is_in(rows.iter().map(|r| r.activity_id)))
        .all(db)
        .await
        .map_err(internal)?;
    let people: HashMap<Uuid, (String, String)> = students::Entity::find()
        .filter(students::Column::Id.is_in(semesters.iter().map(|s| s.student_id)))
        .all(db)
        .await
        .map_err(internal)?
        .into_iter()
        .map(|s| (s.id, (s.code, s.name)))
        .collect();
    Ok(semesters.into_iter().filter_map(|s| people.get(&s.student_id).map(|p| (s.id, p.clone()))).collect())
}

pub async fn load_sheet<C: ConnectionTrait>(db: &C, teach: &teaches::Model) -> Result<GradeSheetResponse, StatusError> {
    let course = courses::Entity::find_by_id(teach.course_id).one(db).await.map_err(internal)?;
    let mut academic_year = None;
    if let Some(activity_id) = teach.activity_id
        && let Some(activity) = activities::Entity::find_by_id(activity_id).one(db).await.map_err(internal)?
    {
        academic_year = academic_years::Entity::find_by_id(activity.academic_year_id).one(db).await.map_err(internal)?.map(|y| y.name);
    }
    let evaluations = evaluations_of(db, teach.id).await?;
    let scale = scale_of(db, teach, course.as_ref()).await?;
    let details = rows_of(db, teach.id).await?;
    let ids: Vec<Uuid> = details.iter().map(|d| d.id).collect();
    let stored = component_marks(db, &ids).await?;
    let people = students_of(db, &details).await?;

    let mut rows: Vec<SheetRow> = details
        .iter()
        .map(|d| {
            let marks: HashMap<Uuid, f64> = evaluations
                .iter()
                .map(|e| (e.id, stored.get(&(d.id, e.id)).and_then(|c| c.mark).map_or(0.0, f64::from)))
                .collect();
            let has_components = evaluations.iter().any(|e| stored.contains_key(&(d.id, e.id)));
            let mark = if has_components { final_mark(&marks, &evaluations) } else { d.mark.unwrap_or(0.0) };
            let grade_id = d
                .grade_id
                .filter(|g| !g.is_nil())
                .or(d.feeder_grade_id.filter(|g| !g.is_nil()))
                .or_else(|| (mark > 0.0).then(|| grade_for_mark(mark, &scale).map(|g| g.id)).flatten());
            let (code, name) = people.get(&d.activity_id).cloned().map_or((None, None), |(c, n)| (Some(c), Some(n)));
            SheetRow {
                detail_activity_id: d.id,
                student_code: code,
                student_name: name,
                is_lock: d.is_lock.unwrap_or(false),
                marks: evaluations.iter().map(|e| ComponentMark { evaluation_id: e.id, mark: marks[&e.id] }).collect(),
                mark,
                grade_id,
            }
        })
        .collect();
    rows.sort_by(|a, b| a.student_code.cmp(&b.student_code).then(a.student_name.cmp(&b.student_name)));

    Ok(GradeSheetResponse {
        teach_id: teach.id,
        teach_name: teach.name.clone(),
        course_code: course.as_ref().map(|c| c.code.clone()),
        course_name: course.as_ref().map(|c| c.name.clone()),
        course_credit: course.as_ref().map(|c| c.total_credit),
        academic_year,
        class_locked: teach.is_lock.unwrap_or(false),
        total_weight: total_weight(&evaluations),
        evaluations,
        scale,
        rows,
    })
}

/// Saves the component marks of `rows` and the final mark and grade that follow from them.
/// Returns the rows saved and the rows refused (not in the class, or final).
pub async fn save_marks<C: ConnectionTrait>(db: &C, teach: &teaches::Model, input: &[SheetRowInput], user: Option<Uuid>) -> Result<(Vec<Uuid>, Vec<Uuid>), StatusError> {
    let evaluations = evaluations_of(db, teach.id).await?;
    if evaluations.is_empty() {
        return Err(StatusError::conflict().brief("The class has no grade components"));
    }
    let course = courses::Entity::find_by_id(teach.course_id).one(db).await.map_err(internal)?;
    let scale = scale_of(db, teach, course.as_ref()).await?;
    let details: HashMap<Uuid, detail_activities::Model> = rows_of(db, teach.id).await?.into_iter().map(|d| (d.id, d)).collect();
    let ids: Vec<Uuid> = input.iter().map(|r| r.detail_activity_id).collect();
    let stored = component_marks(db, &ids).await?;
    let now = Utc::now().naive_utc();

    let (mut saved, mut failed) = (Vec::new(), Vec::new());
    for row in input {
        let Some(detail) = details.get(&row.detail_activity_id).filter(|d| !d.is_lock.unwrap_or(false)) else {
            failed.push(row.detail_activity_id);
            continue;
        };
        let sent: HashMap<Uuid, f64> = row.marks.iter().map(|m| (m.evaluation_id, clamp_mark(m.mark))).collect();
        let marks: HashMap<Uuid, f64> = evaluations.iter().map(|e| (e.id, sent.get(&e.id).copied().unwrap_or(0.0))).collect();
        for evaluation in &evaluations {
            let mark = marks[&evaluation.id];
            let total = mark * evaluation.weight / 100.0;
            match stored.get(&(detail.id, evaluation.id)) {
                Some(existing) => {
                    let mut model = existing.clone().into_active_model();
                    model.mark = Set(Some(mark as f32));
                    model.percentage = Set(Some(evaluation.weight as f32));
                    model.total = Set(Some(total as f32));
                    model.name = Set(Some(evaluation.name.clone()));
                    model.updated_at = Set(Some(now));
                    model.updated_by = Set(user);
                    model.update(db).await.map_err(internal)?;
                }
                None => {
                    components::ActiveModel {
                        id: Set(Uuid::now_v7()),
                        name: Set(Some(evaluation.name.clone())),
                        detail_activity_id: Set(detail.id),
                        course_evaluation_planning_id: Set(evaluation.id),
                        mark: Set(Some(mark as f32)),
                        percentage: Set(Some(evaluation.weight as f32)),
                        total: Set(Some(total as f32)),
                        created_at: Set(Some(now)),
                        updated_at: Set(Some(now)),
                        deleted_at: Set(None),
                        sync_at: Set(None),
                        created_by: Set(user),
                        updated_by: Set(user),
                    }
                    .insert(db)
                    .await
                    .map_err(internal)?;
                }
            }
        }
        let mark = final_mark(&marks, &evaluations);
        let mut model = detail.clone().into_active_model();
        model.mark = Set(Some(mark));
        model.grade_id = Set(grade_for_mark(mark, &scale).map(|g| g.id));
        model.updated_at = Set(Some(now));
        model.updated_by = Set(user);
        model.update(db).await.map_err(internal)?;
        saved.push(detail.id);
    }
    Ok((saved, failed))
}

/// Makes every grade of the class final. Refused unless the component weights add up to 100.
pub async fn finalise<C: ConnectionTrait>(db: &C, teach: &teaches::Model, user: Option<Uuid>) -> Result<(), StatusError> {
    if !weights_valid(&evaluations_of(db, teach.id).await?) {
        return Err(StatusError::conflict().brief("The component weights must add up to 100"));
    }
    let now = Utc::now().naive_utc();
    for detail in rows_of(db, teach.id).await?.into_iter().filter(|d| !d.is_lock.unwrap_or(false)) {
        let mut model = detail.into_active_model();
        model.is_lock = Set(Some(true));
        model.updated_at = Set(Some(now));
        model.updated_by = Set(user);
        model.update(db).await.map_err(internal)?;
    }
    Ok(())
}

/// Gives a class without components those its course plans, otherwise the standard five. Does nothing when the class
/// already has components.
pub async fn seed_components<C: ConnectionTrait>(db: &C, teach: &teaches::Model, user: Option<Uuid>) -> Result<(), StatusError> {
    if !evaluations_of(db, teach.id).await?.is_empty() {
        return Ok(());
    }
    let planned = course_evaluation_plannings::Entity::find()
        .filter(course_evaluation_plannings::Column::CourseId.eq(teach.course_id))
        .filter(course_evaluation_plannings::Column::DeletedAt.is_null())
        .order_by_asc(course_evaluation_plannings::Column::Code)
        .all(db)
        .await
        .map_err(internal)?;
    let items: Vec<(String, f64, Option<Uuid>)> = if planned.is_empty() {
        DEFAULT_COMPONENTS.iter().map(|(name, weight)| ((*name).to_owned(), *weight, None)).collect()
    } else {
        planned.into_iter().map(|p| (p.name, p.percentage.map_or(0.0, f64::from), Some(p.evaluation_type_id))).collect()
    };
    let now = Utc::now().naive_utc();
    for (i, (name, weight, evaluation_type)) in items.into_iter().enumerate() {
        teach_evaluations::ActiveModel {
            id: Set(Uuid::now_v7()),
            thread: Set(Some(i as i32 + 1)),
            name: Set(Some(name)),
            english_name: Set(None),
            evaluation_weight: Set(Some(weight as f32)),
            evaluation_type_id: Set(evaluation_type),
            feeder_id: Set(None),
            created_at: Set(Some(now)),
            updated_at: Set(Some(now)),
            deleted_at: Set(None),
            sync_at: Set(None),
            created_by: Set(user),
            updated_by: Set(user),
            teach_id: Set(Some(teach.id)),
        }
        .insert(db)
        .await
        .map_err(internal)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn evaluation(n: u128, weight: f64) -> SheetEvaluation {
        SheetEvaluation { id: Uuid::from_u128(n), name: format!("E{n}"), weight, thread: n as i32 }
    }

    fn grade(n: u128, letter: &str, minimum: f64, maximum: f64) -> SheetGrade {
        SheetGrade { id: Uuid::from_u128(n), alphabet_code: Some(letter.into()), name: letter.into(), grade: 0.0, minimum, maximum }
    }

    #[test]
    fn the_final_mark_weighs_clamped_component_marks() {
        let evaluations = [evaluation(1, 40.0), evaluation(2, 60.0)];
        let marks = HashMap::from([(Uuid::from_u128(1), 80.0), (Uuid::from_u128(2), 150.0)]);
        assert_eq!(final_mark(&marks, &evaluations), 92.0, "150 counts as 100");
        assert_eq!(final_mark(&HashMap::from([(Uuid::from_u128(1), 77.777)]), &evaluations), 31.11, "rounded to two places, a missing mark is 0");
        assert_eq!(final_mark(&HashMap::new(), &[]).to_string(), "0");
        assert_eq!((clamp_mark(-5.0), clamp_mark(f64::NAN)), (0.0, 0.0));
        assert!(weights_valid(&evaluations) && !weights_valid(&evaluations[..1]));
    }

    #[test]
    fn a_mark_finds_its_grade_even_between_ranges() {
        let scale = [grade(1, "A", 80.0, 100.0), grade(2, "B", 70.0, 79.99), grade(3, "C", 60.0, 69.99)];
        let letter = |mark| grade_for_mark(mark, &scale).and_then(|g| g.alphabet_code.clone());
        assert_eq!(letter(85.0).as_deref(), Some("A"));
        assert_eq!(letter(79.995).as_deref(), Some("B"), "between ranges takes the highest minimum reached");
        assert_eq!(letter(10.0).as_deref(), Some("C"), "below the scale takes the lowest row");
        assert!(grade_for_mark(50.0, &[]).is_none());
    }
}
