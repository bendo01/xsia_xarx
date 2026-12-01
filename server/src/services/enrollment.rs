//! KRS enrollment rules for student callers, and the classes a student may take in a semester.
//!
//! The offered-class rule follows `buildOfferings` in `web_app/src/lib/enrollment-build.ts`, and the
//! block reasons follow `enrollBlocker` in `web_app/src/lib/enrollment-rules.ts`.

use std::collections::{HashMap, HashSet};

use sea_orm::{ColumnTrait, Condition, ConnectionTrait, DbErr, EntityTrait, QueryFilter};
use uuid::Uuid;

use crate::dtos::academic::student::campaign::detail_activities::CreateDetailActivityRequest;
use crate::models::academic::campaign::transaction::{teach_decrees, teaches};
use crate::models::academic::course::master::courses;
use crate::models::academic::student::campaign::student_activities;
use crate::models::academic::student::master::students;

/// Why a class cannot be taken, in the order the checks are made
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Block {
    Locked,
    ClassLocked,
    AlreadyEnrolled,
    DuplicateCourse,
    Full,
    CreditLimit,
}

impl Block {
    pub fn code(self) -> &'static str {
        match self {
            Self::Locked => "LOCKED",
            Self::ClassLocked => "CLASS_LOCKED",
            Self::AlreadyEnrolled => "ALREADY_ENROLLED",
            Self::DuplicateCourse => "DUPLICATE_COURSE",
            Self::Full => "FULL",
            Self::CreditLimit => "CREDIT_LIMIT",
        }
    }
}

/// A course already on the student's plan
#[derive(Debug, Clone, Copy)]
pub struct Taken {
    pub teach_id: Option<Uuid>,
    pub course_id: Uuid,
    pub credit: f64,
}

/// The facts about one offered class and the semester it would be added to
#[derive(Debug, Clone, Copy)]
pub struct Candidate {
    pub semester_locked: bool,
    pub class_locked: bool,
    pub teach_id: Uuid,
    pub course_id: Uuid,
    pub credit: f64,
    pub seats_taken: u64,
    pub max_member: Option<i32>,
}

pub fn blocker(candidate: &Candidate, taken: &[Taken], max_credits: f64) -> Option<Block> {
    let total: f64 = taken.iter().map(|t| t.credit).sum();
    if candidate.semester_locked {
        Some(Block::Locked)
    } else if candidate.class_locked {
        Some(Block::ClassLocked)
    } else if taken.iter().any(|t| t.teach_id == Some(candidate.teach_id)) {
        Some(Block::AlreadyEnrolled)
    } else if taken.iter().any(|t| t.course_id == candidate.course_id) {
        Some(Block::DuplicateCourse)
    } else if candidate.max_member.is_some_and(|max| candidate.seats_taken >= max.max(0) as u64) {
        Some(Block::Full)
    } else if total + candidate.credit > max_credits {
        Some(Block::CreditLimit)
    } else {
        None
    }
}

/// What decides whether a class is offered for a semester
#[derive(Debug, Clone, Copy)]
pub struct Placement {
    pub teach_activity_id: Option<Uuid>,
    pub teach_decree_id: Uuid,
    pub course_unit_id: Uuid,
}

/// A class is offered when it sits on the semester's activity or on one of that activity's decrees.
/// A class of another unit's course is hidden unless it is tied to an activity itself.
pub fn is_offered(class: &Placement, target_activity_id: Uuid, decree_ids: &HashSet<Uuid>, student_unit_id: Option<Uuid>) -> bool {
    let on_semester = class.teach_activity_id == Some(target_activity_id) || decree_ids.contains(&class.teach_decree_id);
    let foreign = student_unit_id.is_some_and(|unit| !class.course_unit_id.is_nil() && class.course_unit_id != unit);
    on_semester && !(foreign && class.teach_activity_id.is_none())
}

/// A student chooses only the class. Marks, grades, credit and the other record fields are set here,
/// whatever the request carried.
pub fn student_request(request: CreateDetailActivityRequest, course_name: &str, course_credit: f64) -> CreateDetailActivityRequest {
    CreateDetailActivityRequest {
        course_id: request.course_id,
        activity_id: request.activity_id,
        teach_id: request.teach_id,
        name: Some(course_name.to_owned()),
        credit: Some(course_credit),
        mark: Some(0.0),
        grade_id: Some(Uuid::nil()),
        feeder_grade_id: Some(Uuid::nil()),
        feeder_id: None,
        curiculum_detail_sequence: Some(0),
        is_lock: Some(false),
    }
}

/// The classes offered for a student's semester, each with its course.
pub async fn offered_classes<C: ConnectionTrait>(
    db: &C,
    activity: &student_activities::Model,
) -> Result<Vec<(teaches::Model, courses::Model)>, DbErr> {
    let target = if activity.unit_activity_id.is_nil() { activity.id } else { activity.unit_activity_id };
    let student_unit = students::Entity::find_by_id(activity.student_id)
        .one(db)
        .await?
        .map(|s| s.unit_id)
        .or(activity.unit_id)
        .filter(|id| !id.is_nil());
    let decree_ids: HashSet<Uuid> = teach_decrees::Entity::find()
        .filter(teach_decrees::Column::ActivityId.eq(target))
        .filter(teach_decrees::Column::DeletedAt.is_null())
        .all(db)
        .await?
        .into_iter()
        .map(|d| d.id)
        .collect();
    let classes = teaches::Entity::find()
        .filter(
            Condition::any()
                .add(teaches::Column::ActivityId.eq(target))
                .add(teaches::Column::TeachDecreeId.is_in(decree_ids.iter().copied())),
        )
        .filter(teaches::Column::DeletedAt.is_null())
        .all(db)
        .await?;
    let courses: HashMap<Uuid, courses::Model> = courses::Entity::find()
        .filter(courses::Column::Id.is_in(classes.iter().map(|c| c.course_id)))
        .filter(courses::Column::DeletedAt.is_null())
        .all(db)
        .await?
        .into_iter()
        .map(|c| (c.id, c))
        .collect();

    Ok(classes
        .into_iter()
        .filter_map(|class| {
            let course = courses.get(&class.course_id)?;
            let placement = Placement { teach_activity_id: class.activity_id, teach_decree_id: class.teach_decree_id, course_unit_id: course.unit_id };
            is_offered(&placement, target, &decree_ids, student_unit).then(|| (class, course.clone()))
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn id(n: u128) -> Uuid {
        Uuid::from_u128(n)
    }

    #[test]
    fn a_class_must_belong_to_the_semester_and_respect_the_unit() {
        let (target, decree, unit, other) = (id(1), id(2), id(3), id(4));
        let decrees = HashSet::from([decree]);
        let class = |activity, decree_id, course_unit| Placement { teach_activity_id: activity, teach_decree_id: decree_id, course_unit_id: course_unit };
        let offered = |c: Placement| is_offered(&c, target, &decrees, Some(unit));

        assert!(offered(class(Some(target), id(9), unit)));
        assert!(offered(class(None, decree, unit)));
        assert!(!offered(class(Some(id(8)), id(9), unit)), "another semester");
        assert!(!offered(class(None, decree, other)), "another unit, not tied to an activity");
        assert!(offered(class(Some(target), id(9), other)), "another unit, tied to this activity");
        assert!(offered(class(None, decree, Uuid::nil())), "course without a unit");
        assert!(is_offered(&class(None, decree, other), target, &decrees, None), "unknown student unit");
    }

    #[test]
    fn block_reasons_are_checked_in_order() {
        let open = Candidate { semester_locked: false, class_locked: false, teach_id: id(1), course_id: id(2), credit: 3.0, seats_taken: 5, max_member: Some(10) };
        let taken = |teach, course, credit| Taken { teach_id: Some(teach), course_id: course, credit };
        let check = |c: &Candidate, t: &[Taken]| blocker(c, t, 24.0);

        assert_eq!(check(&open, &[]), None);
        assert_eq!(check(&open, &[taken(id(7), id(8), 21.0)]), None, "exactly at the limit");
        assert_eq!(check(&open, &[taken(id(7), id(8), 22.0)]), Some(Block::CreditLimit));
        assert_eq!(check(&Candidate { seats_taken: 10, ..open }, &[]), Some(Block::Full));
        assert_eq!(check(&Candidate { max_member: None, seats_taken: 999, ..open }, &[]), None);
        assert_eq!(check(&open, &[taken(id(7), id(2), 3.0)]), Some(Block::DuplicateCourse));
        assert_eq!(check(&open, &[taken(id(1), id(2), 3.0)]), Some(Block::AlreadyEnrolled));
        let everything = Candidate { semester_locked: true, class_locked: true, seats_taken: 10, ..open };
        assert_eq!(check(&everything, &[taken(id(1), id(2), 30.0)]), Some(Block::Locked));
        assert_eq!(check(&Candidate { semester_locked: false, ..everything }, &[taken(id(1), id(2), 30.0)]), Some(Block::ClassLocked));
        assert_eq!(Block::CreditLimit.code(), "CREDIT_LIMIT");
    }

    #[test]
    fn a_student_request_keeps_only_the_chosen_class() {
        let forged = CreateDetailActivityRequest {
            course_id: id(1),
            activity_id: id(2),
            teach_id: Some(id(3)),
            name: Some("Anything".into()),
            credit: Some(0.0),
            mark: Some(100.0),
            grade_id: Some(id(4)),
            feeder_grade_id: Some(id(5)),
            feeder_id: Some(id(6)),
            curiculum_detail_sequence: Some(9),
            is_lock: Some(true),
        };
        let clean = student_request(forged, "Sample Course", 3.0);
        assert_eq!((clean.course_id, clean.activity_id, clean.teach_id), (id(1), id(2), Some(id(3))));
        assert_eq!((clean.name.as_deref(), clean.credit, clean.mark), (Some("Sample Course"), Some(3.0), Some(0.0)));
        assert_eq!((clean.grade_id, clean.feeder_grade_id, clean.feeder_id), (Some(Uuid::nil()), Some(Uuid::nil()), None));
        assert_eq!((clean.curiculum_detail_sequence, clean.is_lock), (Some(0), Some(false)));
    }
}
