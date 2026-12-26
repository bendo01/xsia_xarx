use std::collections::{BTreeMap, HashMap, HashSet};

use salvo::prelude::*;
use sea_orm::prelude::Decimal;
use sea_orm::{ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter, QuerySelect};
use uuid::Uuid;

use crate::controllers::chart::common::{internal, round1};
use crate::dtos::chart::{
    ChartSlice, LecturerChartResponse, LecturerCreditWeightItem, LecturerTotalsChart,
    LecturerYearStat,
};
use crate::models::academic::campaign::transaction::{activities, teach_lecturers, teaches};
use crate::models::academic::course::master::courses;
use crate::models::academic::general::reference::academic_years;
use crate::models::academic::student::adviser::counsellors;
use crate::models::academic::student::final_assignment::transaction::advisers;
use crate::services::auth::person_scope::readable_lecturer;

/// Optimized lecturer chart endpoint using pure SeaORM projected queries in parallel.
#[endpoint(tags("Charts"), status_codes(200, 400, 404, 500), parameters(("lecturer_id" = uuid::Uuid, Path)))]
pub async fn overview(
    req: &mut Request,
    depot: &mut Depot,
) -> Result<Json<LecturerChartResponse>, StatusError> {
    let db = depot
        .get_typed::<DatabaseConnection>()
        .map_err(|_| StatusError::internal_server_error().brief("Database connection missing"))?;

    let id_str = req
        .param::<String>("lecturer_id")
        .or_else(|| req.param::<String>("id"))
        .ok_or_else(|| StatusError::bad_request().brief("Missing parameter lecturer_id"))?;
    let lecturer_id = Uuid::parse_str(&id_str)
        .map_err(|_| StatusError::bad_request().brief("Invalid UUID format"))?;

    let lecturer = readable_lecturer(db, depot, lecturer_id).await?;

    // Wave 1: teach_lecturers projection + distinct advisee IDs in parallel
    let tl_fut = teach_lecturers::Entity::find()
        .filter(teach_lecturers::Column::DeletedAt.is_null())
        .filter(teach_lecturers::Column::LecturerId.eq(lecturer_id))
        .select_only()
        .column(teach_lecturers::Column::TeachId)
        .column(teach_lecturers::Column::Credit)
        .column(teach_lecturers::Column::Planning)
        .column(teach_lecturers::Column::Realization)
        .into_tuple::<(Uuid, Option<Decimal>, i32, i32)>()
        .all(db);

    let academic_advisees_fut = counsellors::Entity::find()
        .filter(counsellors::Column::DeletedAt.is_null())
        .filter(counsellors::Column::LecturerId.eq(lecturer_id))
        .select_only()
        .column(counsellors::Column::StudentId)
        .distinct()
        .into_tuple::<Uuid>()
        .all(db);

    let fa_advisees_fut = advisers::Entity::find()
        .filter(advisers::Column::DeletedAt.is_null())
        .filter(advisers::Column::LecturerId.eq(lecturer_id))
        .select_only()
        .column(advisers::Column::DetailActivityId)
        .distinct()
        .into_tuple::<Uuid>()
        .all(db);

    let (tl_rows, academic_advisee_ids, fa_advisee_ids) =
        tokio::try_join!(tl_fut, academic_advisees_fut, fa_advisees_fut).map_err(internal)?;

    let academic_advisees = academic_advisee_ids.len() as i64;
    let final_assignment_advisees = fa_advisee_ids.len() as i64;

    if tl_rows.is_empty() {
        return Ok(Json(LecturerChartResponse {
            lecturer_id: lecturer.id,
            code: lecturer.code,
            nidn: lecturer.alternative_code,
            name: lecturer.name,
            totals: LecturerTotalsChart {
                classes: 0,
                credits: 0.0,
                planned: 0,
                realized: 0,
                completion_rate: None,
                courses_taught: 0,
                academic_advisees,
                final_assignment_advisees,
            },
            yearly_trend: Vec::new(),
            classes_by_credit: Vec::new(),
            most_taught_courses: Vec::new(),
        }));
    }

    // Wave 2: fetch minimal teaches projections
    let teach_ids: Vec<Uuid> = tl_rows
        .iter()
        .map(|(tid, _, _, _)| *tid)
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();

    let teach_rows = teaches::Entity::find()
        .filter(teaches::Column::DeletedAt.is_null())
        .filter(teaches::Column::Id.is_in(teach_ids))
        .select_only()
        .column(teaches::Column::Id)
        .column(teaches::Column::CourseId)
        .column(teaches::Column::ActivityId)
        .column(teaches::Column::Name)
        .into_tuple::<(Uuid, Uuid, Option<Uuid>, Option<String>)>()
        .all(db)
        .await
        .map_err(internal)?;

    let teach_map: HashMap<Uuid, (Uuid, Option<Uuid>, Option<String>)> = teach_rows
        .into_iter()
        .map(|(id, cid, aid, name)| (id, (cid, aid, name)))
        .collect();

    // Wave 3: fetch minimal courses & activities projections in parallel
    let course_ids: Vec<Uuid> = teach_map
        .values()
        .map(|(cid, _, _)| *cid)
        .filter(|id| !id.is_nil())
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();
    let act_ids: Vec<Uuid> = teach_map
        .values()
        .filter_map(|(_, aid, _)| *aid)
        .filter(|id| !id.is_nil())
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();

    let courses_fut = async {
        if course_ids.is_empty() {
            return Ok(Vec::new());
        }
        courses::Entity::find()
            .filter(courses::Column::DeletedAt.is_null())
            .filter(courses::Column::Id.is_in(course_ids))
            .select_only()
            .column(courses::Column::Id)
            .column(courses::Column::Name)
            .column(courses::Column::TotalCredit)
            .into_tuple::<(Uuid, String, f64)>()
            .all(db)
            .await
    };
    let acts_fut = async {
        if act_ids.is_empty() {
            return Ok(Vec::new());
        }
        activities::Entity::find()
            .filter(activities::Column::DeletedAt.is_null())
            .filter(activities::Column::Id.is_in(act_ids))
            .select_only()
            .column(activities::Column::Id)
            .column(activities::Column::AcademicYearId)
            .into_tuple::<(Uuid, Uuid)>()
            .all(db)
            .await
    };

    let (course_rows, act_rows) = tokio::try_join!(courses_fut, acts_fut).map_err(internal)?;

    let course_map: HashMap<Uuid, (String, f64)> = course_rows
        .into_iter()
        .map(|(id, name, credit)| (id, (name, credit)))
        .collect();
    let act_to_ay: HashMap<Uuid, Uuid> = act_rows.into_iter().collect();

    // Wave 4: fetch minimal academic_years projections
    let ay_ids: Vec<Uuid> = act_to_ay
        .values()
        .copied()
        .filter(|id| !id.is_nil())
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();

    let ay_map: HashMap<Uuid, (i32, String)> = if ay_ids.is_empty() {
        HashMap::new()
    } else {
        academic_years::Entity::find()
            .filter(academic_years::Column::DeletedAt.is_null())
            .filter(academic_years::Column::Id.is_in(ay_ids))
            .select_only()
            .column(academic_years::Column::Id)
            .column(academic_years::Column::Code)
            .column(academic_years::Column::Name)
            .into_tuple::<(Uuid, i32, String)>()
            .all(db)
            .await
            .map_err(internal)?
            .into_iter()
            .map(|(id, code, name)| (id, (code, name)))
            .collect()
    };

    // Aggregate totals, yearly trend, credit weights, and top courses
    let mut total_classes = 0i64;
    let mut total_credits = 0.0f64;
    let mut total_planned = 0i64;
    let mut total_realized = 0i64;
    let mut distinct_courses: HashSet<Uuid> = HashSet::new();

    let mut by_year: HashMap<Uuid, LecturerYearStat> = HashMap::new();
    let mut by_credit_tenths: BTreeMap<i64, i64> = BTreeMap::new();
    let mut by_course_name: HashMap<String, i64> = HashMap::new();

    for (teach_id, tl_credit, planning, realization) in tl_rows {
        let Some((course_id, act_id, teach_name)) = teach_map.get(&teach_id) else {
            continue;
        };
        let course = course_map.get(course_id);
        let eff_credit = tl_credit
            .and_then(|d| d.to_string().parse::<f64>().ok())
            .filter(|&c| c > 0.0)
            .or_else(|| course.map(|(_, c)| *c))
            .unwrap_or(0.0);

        total_classes += 1;
        total_credits += eff_credit;
        total_planned += planning as i64;
        total_realized += realization as i64;

        if !course_id.is_nil() {
            distinct_courses.insert(*course_id);
        }

        if eff_credit > 0.0 {
            let key = (eff_credit * 10.0).round() as i64;
            *by_credit_tenths.entry(key).or_insert(0) += 1;
        }

        let cname = course
            .map(|(n, _)| n.trim().to_string())
            .filter(|s| !s.is_empty())
            .or_else(|| teach_name.as_deref().map(|s| s.trim().to_string()).filter(|s| !s.is_empty()))
            .unwrap_or_else(|| "Mata Kuliah".to_string());
        *by_course_name.entry(cname).or_insert(0) += 1;

        if let Some(aid) = act_id
            && let Some(ay_id) = act_to_ay.get(aid)
            && let Some((ay_code, ay_name)) = ay_map.get(ay_id)
        {
            let entry = by_year.entry(*ay_id).or_insert_with(|| LecturerYearStat {
                year_id: *ay_id,
                year_name: if !ay_name.trim().is_empty() {
                    ay_name.clone()
                } else {
                    ay_code.to_string()
                },
                year_code: *ay_code as i64,
                credits: 0.0,
                classes: 0,
                planned: 0,
                realized: 0,
            });
            entry.credits += eff_credit;
            entry.classes += 1;
            entry.planned += planning as i64;
            entry.realized += realization as i64;
        }
    }

    let mut yearly_trend: Vec<LecturerYearStat> = by_year
        .into_values()
        .map(|mut y| {
            y.credits = round1(y.credits);
            y
        })
        .collect();
    yearly_trend.sort_by(|a, b| a.year_code.cmp(&b.year_code).then_with(|| a.year_name.cmp(&b.year_name)));

    let mut classes_by_credit: Vec<LecturerCreditWeightItem> = by_credit_tenths
        .into_iter()
        .map(|(tenths, classes)| LecturerCreditWeightItem {
            credit: tenths as f64 / 10.0,
            classes,
        })
        .collect();
    classes_by_credit.sort_by(|a, b| {
        b.classes.cmp(&a.classes).then_with(|| {
            b.credit
                .partial_cmp(&a.credit)
                .unwrap_or(std::cmp::Ordering::Equal)
        })
    });

    let mut most_taught_courses: Vec<ChartSlice> = by_course_name
        .into_iter()
        .map(|(name, classes)| ChartSlice {
            name,
            value: classes as f64,
        })
        .collect();
    most_taught_courses.sort_by(|a, b| {
        b.value
            .partial_cmp(&a.value)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| a.name.cmp(&b.name))
    });
    most_taught_courses.truncate(8);

    let completion_rate = (total_planned > 0)
        .then(|| ((total_realized as f64 / total_planned as f64) * 100.0).round().min(100.0) as i64);

    Ok(Json(LecturerChartResponse {
        lecturer_id: lecturer.id,
        code: lecturer.code,
        nidn: lecturer.alternative_code,
        name: lecturer.name,
        totals: LecturerTotalsChart {
            classes: total_classes,
            credits: round1(total_credits),
            planned: total_planned,
            realized: total_realized,
            completion_rate,
            courses_taught: distinct_courses.len() as i64,
            academic_advisees,
            final_assignment_advisees,
        },
        yearly_trend,
        classes_by_credit,
        most_taught_courses,
    }))
}
