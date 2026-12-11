//! Who may read a person (`person/master/individual/{id}`) or a lecturer record (`academic/lecturer/master/lecturers/{id}`).
//!
//! Route permissions let many roles call these endpoints, so without this every caller could read anyone's record,
//! phone numbers and email addresses included. The rules:
//!
//! - administrators and the institution managers (`INSTITUTION_ADMIN_POSITION_TYPE_IDS`) read everyone;
//! - everyone reads their own person and their own lecturer record, whatever role is active;
//! - staff read the students of their units, the lecturers homebased there and the employees placed there;
//! - lecturers read the people of the students in their data scope (taught or advised);
//! - students read only themselves.
//!
//! The lecturer list (`lecturers` index) keeps every lecturer's name, code and titles, since people pick lecturers by
//! name. Their personal and employment fields stay only on the ones [`readable_lecturer_ids`] names.
//!
//! A record outside these rules answers "not found", like one that does not exist.

use std::collections::HashSet;

use salvo::prelude::*;
use sea_orm::sea_query::Query;
use sea_orm::{ColumnTrait, Condition, ConnectionTrait, EntityName, EntityTrait, QueryFilter};
use uuid::Uuid;

use crate::middleware::auth::auth_user_id;
use crate::middleware::rbac::INSTITUTION_ADMIN_POSITION_TYPE_IDS;
use crate::models::academic::lecturer::master::lecturers;
use crate::models::academic::lecturer::transaction::homebases;
use crate::models::academic::student::master::students;
use crate::models::auth::{role, user};
use crate::models::institution::master::{employees, staffes};
use crate::services::auth::data_scope::{DataScope, ScopedEntity};

const LECTURER_ROLEABLE_TYPE: &str = "App\\Models\\Academic\\Lecturer\\Master\\Lecturer";

fn internal(e: sea_orm::DbErr) -> StatusError {
    StatusError::internal_server_error().brief(e.to_string())
}

/// Everyone, for administrators and institution managers
fn reads_everyone(scope: &DataScope, depot: &Depot) -> bool {
    matches!(scope, DataScope::All)
        || depot
            .get::<role::Model>("active_role")
            .ok()
            .and_then(|r| r.position_type_id)
            .is_some_and(|p| INSTITUTION_ADMIN_POSITION_TYPE_IDS.contains(&p))
}

/// The person behind the signed-in user
async fn own_individual<C: ConnectionTrait>(
    db: &C,
    depot: &Depot,
) -> Result<Option<Uuid>, StatusError> {
    let Some(user_id) = auth_user_id(depot) else {
        return Ok(None);
    };
    Ok(user::Entity::find_by_id(user_id)
        .one(db)
        .await
        .map_err(internal)?
        .map(|u| u.individual_id)
        .filter(|id| !id.is_nil()))
}

async fn exists<E: EntityTrait, C: ConnectionTrait>(
    db: &C,
    condition: Condition,
) -> Result<bool, StatusError> {
    Ok(E::find()
        .filter(condition)
        .one(db)
        .await
        .map_err(internal)?
        .is_some())
}

/// Lecturers with a homebase in one of `unit_ids`
fn homebased_in(unit_ids: impl IntoIterator<Item = Uuid>) -> sea_orm::sea_query::SelectStatement {
    Query::select()
        .column((homebases::Entity, homebases::Column::LecturerId))
        .from(homebases::Entity.table_ref())
        .and_where(homebases::Column::UnitId.is_in(unit_ids))
        .and_where(homebases::Column::DeletedAt.is_null())
        .to_owned()
}

/// Whether the caller may read the person `individual_id`.
pub async fn can_read_individual<C: ConnectionTrait>(
    db: &C,
    depot: &Depot,
    scope: &DataScope,
    individual_id: Uuid,
) -> Result<bool, StatusError> {
    if reads_everyone(scope, depot) || own_individual(db, depot).await? == Some(individual_id) {
        return Ok(true);
    }
    // A student in scope (for a student, only themselves)
    if let Some(in_scope) = students::Entity::scope_condition(scope) {
        let student = Condition::all()
            .add(students::Column::IndividualId.eq(individual_id))
            .add(students::Column::DeletedAt.is_null())
            .add(in_scope);
        if exists::<students::Entity, _>(db, student).await? {
            return Ok(true);
        }
    }
    let DataScope::Units(unit_ids) = scope else {
        return Ok(false);
    };
    if unit_ids.is_empty() {
        return Ok(false);
    }
    let lecturer = Condition::all()
        .add(lecturers::Column::IndividualId.eq(individual_id))
        .add(lecturers::Column::DeletedAt.is_null())
        .add(lecturers::Column::Id.in_subquery(homebased_in(unit_ids.iter().copied())));
    if exists::<lecturers::Entity, _>(db, lecturer).await? {
        return Ok(true);
    }
    if !individual_id.is_nil() {
        let direct_staff = Condition::all()
            .add(staffes::Column::EmployeeId.eq(individual_id))
            .add(staffes::Column::UnitId.is_in(unit_ids.iter().copied()))
            .add(staffes::Column::DeletedAt.is_null());
        if exists::<staffes::Entity, _>(db, direct_staff).await? {
            return Ok(true);
        }
    }
    let placed = Query::select()
        .column((staffes::Entity, staffes::Column::EmployeeId))
        .from(staffes::Entity.table_ref())
        .and_where(staffes::Column::UnitId.is_in(unit_ids.iter().copied()))
        .and_where(staffes::Column::DeletedAt.is_null())
        .to_owned();
    let employee = Condition::all()
        .add(employees::Column::IndividualId.eq(individual_id))
        .add(employees::Column::DeletedAt.is_null())
        .add(employees::Column::Id.in_subquery(placed));
    exists::<employees::Entity, _>(db, employee).await
}

/// Whether the caller may read the lecturer record `lecturer`.
pub async fn can_read_lecturer<C: ConnectionTrait>(
    db: &C,
    depot: &Depot,
    scope: &DataScope,
    lecturer: &lecturers::Model,
) -> Result<bool, StatusError> {
    if reads_everyone(scope, depot)
        || own_individual(db, depot).await? == Some(lecturer.individual_id)
    {
        return Ok(true);
    }
    // One of the user's own roles acts for this lecturer
    if let Some(user_id) = auth_user_id(depot) {
        let own_role = Condition::all()
            .add(role::Column::UserId.eq(user_id))
            .add(role::Column::RoleableType.eq(LECTURER_ROLEABLE_TYPE))
            .add(role::Column::RoleableId.eq(lecturer.id))
            .add(role::Column::DeletedAt.is_null());
        if exists::<role::Entity, _>(db, own_role).await? {
            return Ok(true);
        }
    }
    let DataScope::Units(unit_ids) = scope else {
        return Ok(false);
    };
    if unit_ids.is_empty() {
        return Ok(false);
    }
    let homebased = Condition::all()
        .add(lecturers::Column::Id.eq(lecturer.id))
        .add(lecturers::Column::Id.in_subquery(homebased_in(unit_ids.iter().copied())));
    exists::<lecturers::Entity, _>(db, homebased).await
}

/// The lecturer `id` if the caller may read it, otherwise "not found".
pub async fn readable_lecturer<C: ConnectionTrait>(
    db: &C,
    depot: &Depot,
    id: Uuid,
) -> Result<lecturers::Model, StatusError> {
    let not_found = || StatusError::not_found().brief("Lecturer not found");
    let lecturer = lecturers::Entity::find_by_id(id)
        .filter(lecturers::Column::DeletedAt.is_null())
        .one(db)
        .await
        .map_err(internal)?
        .ok_or_else(not_found)?;
    let scope = DataScope::resolve(db, depot).await?;
    if can_read_lecturer(db, depot, &scope, &lecturer).await? {
        Ok(lecturer)
    } else {
        Err(not_found())
    }
}

/// Which of `lecturers` the caller may read in full, by the same rules as [`can_read_lecturer`], in one query per rule
/// instead of one per row.
pub async fn readable_lecturer_ids<C: ConnectionTrait>(
    db: &C,
    depot: &Depot,
    scope: &DataScope,
    lecturers: &[lecturers::Model],
) -> Result<HashSet<Uuid>, StatusError> {
    if reads_everyone(scope, depot) {
        return Ok(lecturers.iter().map(|l| l.id).collect());
    }
    let own_person = own_individual(db, depot).await?;
    let mut readable: HashSet<Uuid> = lecturers
        .iter()
        .filter(|l| Some(l.individual_id) == own_person)
        .map(|l| l.id)
        .collect();
    let ids: Vec<Uuid> = lecturers.iter().map(|l| l.id).collect();

    if let Some(user_id) = auth_user_id(depot) {
        let own_roles = role::Entity::find()
            .filter(role::Column::UserId.eq(user_id))
            .filter(role::Column::RoleableType.eq(LECTURER_ROLEABLE_TYPE))
            .filter(role::Column::RoleableId.is_in(ids.iter().copied()))
            .filter(role::Column::DeletedAt.is_null())
            .all(db)
            .await
            .map_err(internal)?;
        readable.extend(own_roles.into_iter().filter_map(|r| r.roleable_id));
    }
    if let DataScope::Units(unit_ids) = scope
        && !unit_ids.is_empty()
    {
        let homebased = homebases::Entity::find()
            .filter(homebases::Column::LecturerId.is_in(ids))
            .filter(homebases::Column::UnitId.is_in(unit_ids.iter().copied()))
            .filter(homebases::Column::DeletedAt.is_null())
            .all(db)
            .await
            .map_err(internal)?;
        readable.extend(homebased.into_iter().map(|h| h.lecturer_id));
    }
    Ok(readable)
}
