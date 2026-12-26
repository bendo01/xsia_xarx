use std::collections::{BTreeMap, HashMap, HashSet};

use salvo::prelude::*;
use sea_orm::sea_query::{Expr, Func};
use sea_orm::{
    ColumnTrait, DatabaseConnection, EntityTrait, JoinType, PaginatorTrait, QueryFilter,
    QueryOrder, QuerySelect, RelationTrait,
};
use uuid::Uuid;

use crate::controllers::chart::common::{
    fetch_core_unit_trends, fetch_student_demographics, internal, is_active_student_status,
    is_inactive_lecturer_status, is_non_nil, is_study_program_type, line_from_tuples, round1,
    round2, slices_from_map, sort_slices, trim_trailing_empty,
};
use crate::dtos::chart::{
    ChartLineData, ChartLineSeries, ChartSlice, InstitutionChartResponse,
    InstitutionProgramScorecard, InstitutionSummaryChart, InstitutionTotalsChart,
};
use crate::models::academic::campaign::transaction::activities as campaign_activities;
use crate::models::academic::candidate::master::candidates;
use crate::models::academic::course::master::{courses, curriculums};
use crate::models::academic::general::reference::academic_years;
use crate::models::academic::lecturer::master::lecturers;
use crate::models::academic::lecturer::reference::statuses as lecturer_statuses;
use crate::models::academic::lecturer::transaction::homebases;
use crate::models::academic::student::campaign::student_activities;
use crate::models::academic::student::master::students;
use crate::models::academic::student::reference::statuses as student_statuses;
use crate::models::institution::master::{institutions, staffes, units};
use crate::models::institution::reference::unit_types;
use crate::models::literate::educations;
use crate::services::auth::data_scope::DataScope;

struct ProgramMeta {
    id: Uuid,
    name: String,
    code: String,
    education: String,
    parent: String,
    active: bool,
    feeder_synced: bool,
}

/// Optimized institution chart endpoint using pure SeaORM `GROUP BY` and projected queries in parallel
/// (replaces 200+ HTTP requests with zero raw SQL).
#[endpoint(tags("Charts"), status_codes(200, 400, 404, 500), parameters(("institution_id" = uuid::Uuid, Path)))]
pub async fn overview(
    req: &mut Request,
    depot: &mut Depot,
) -> Result<Json<InstitutionChartResponse>, StatusError> {
    let db = depot
        .get_typed::<DatabaseConnection>()
        .map_err(|_| StatusError::internal_server_error().brief("Database connection missing"))?;

    let id_str = req
        .param::<String>("institution_id")
        .or_else(|| req.param::<String>("id"))
        .ok_or_else(|| StatusError::bad_request().brief("Missing parameter institution_id"))?;
    let institution_id = Uuid::parse_str(&id_str)
        .map_err(|_| StatusError::bad_request().brief("Invalid UUID format"))?;

    let scope = DataScope::resolve(db, depot).await?;
    if matches!(scope, DataScope::Student(_) | DataScope::Lecturer(_)) {
        return Err(StatusError::not_found().brief("Institution not found"));
    }

    // Wave 1: Institution + units + unit_types + educations in parallel
    let inst_fut = institutions::Entity::find_by_id(institution_id)
        .filter(institutions::Column::DeletedAt.is_null())
        .select_only()
        .column(institutions::Column::Name)
        .column(institutions::Column::Code)
        .into_tuple::<(Option<String>, Option<String>)>()
        .one(db);

    let units_fut = units::Entity::find()
        .filter(units::Column::DeletedAt.is_null())
        .filter(units::Column::InstitutionId.eq(institution_id))
        .order_by_asc(units::Column::Name)
        .select_only()
        .column(units::Column::Id)
        .column(units::Column::Name)
        .column(units::Column::Code)
        .column(units::Column::IsActive)
        .column(units::Column::UnitTypeId)
        .column(units::Column::EducationId)
        .column(units::Column::ParentId)
        .column(units::Column::FeederId)
        .into_tuple::<(
            Uuid,
            Option<String>,
            Option<String>,
            bool,
            Uuid,
            Uuid,
            Option<Uuid>,
            Option<Uuid>,
        )>()
        .all(db);

    let unit_types_fut = unit_types::Entity::find()
        .filter(unit_types::Column::DeletedAt.is_null())
        .select_only()
        .column(unit_types::Column::Id)
        .column(unit_types::Column::Code)
        .column(unit_types::Column::Name)
        .into_tuple::<(Uuid, i32, String)>()
        .all(db);

    let edus_fut = educations::Entity::find()
        .filter(educations::Column::DeletedAt.is_null())
        .select_only()
        .column(educations::Column::Id)
        .column(educations::Column::Name)
        .into_tuple::<(Uuid, String)>()
        .all(db);

    let (inst_opt, unit_rows, ut_rows, edu_rows) =
        tokio::try_join!(inst_fut, units_fut, unit_types_fut, edus_fut).map_err(internal)?;

    let Some((inst_name_opt, inst_code_opt)) = inst_opt else {
        return Err(StatusError::not_found().brief("Institution not found"));
    };
    let institution_name = inst_name_opt
        .filter(|n| !n.trim().is_empty())
        .or(inst_code_opt)
        .unwrap_or_default();

    let ut_map: HashMap<Uuid, (i32, String)> =
        ut_rows.into_iter().map(|(id, code, name)| (id, (code, name))).collect();
    let edu_map: HashMap<Uuid, String> = edu_rows.into_iter().collect();
    let unit_name_map: HashMap<Uuid, String> = unit_rows
        .iter()
        .map(|(id, name, code, ..)| {
            let label = name
                .clone()
                .filter(|n| !n.trim().is_empty())
                .or_else(|| code.clone().filter(|c| !c.trim().is_empty()))
                .unwrap_or_else(|| id.to_string());
            (*id, label)
        })
        .collect();

    let mut all_scoped_unit_ids: Vec<Uuid> = Vec::new();
    let mut programs_meta: Vec<ProgramMeta> = Vec::new();
    for (uid, name, code, is_active, ut_id, edu_id, parent_id, feeder_id) in unit_rows {
        if !scope.allows_unit(uid) {
            continue;
        }
        all_scoped_unit_ids.push(uid);

        let ut_info = ut_map.get(&ut_id);
        let ut_code = ut_info.map(|(c, _)| *c);
        let ut_name = ut_info.map(|(_, n)| n.as_str());
        if is_study_program_type(ut_code, ut_name) {
            let code_str = code.unwrap_or_default();
            let display = name
                .filter(|n| !n.trim().is_empty())
                .unwrap_or_else(|| if !code_str.is_empty() { code_str.clone() } else { uid.to_string() });
            programs_meta.push(ProgramMeta {
                id: uid,
                name: display,
                code: code_str,
                education: edu_map.get(&edu_id).cloned().unwrap_or_default(),
                parent: parent_id
                    .and_then(|pid| unit_name_map.get(&pid).cloned())
                    .unwrap_or_default(),
                active: is_active,
                feeder_synced: is_non_nil(feeder_id),
            });
        }
    }

    if let DataScope::Units(_) = scope
        && all_scoped_unit_ids.is_empty()
    {
        return Err(StatusError::not_found().brief("Institution not found"));
    }

    let program_ids: Vec<Uuid> = programs_meta.iter().map(|p| p.id).collect();

    // Wave 2: Core trends, full-census demographics, summary counters, and per-program scorecard aggregates in parallel
    let trends_fut = fetch_core_unit_trends(db, &program_ids);
    let demo_fut = fetch_student_demographics(db, &all_scoped_unit_ids);

    // Summary counters & students by status across all scoped units
    let summary_fut = async {
        let total_students_fut = async {
            if all_scoped_unit_ids.is_empty() {
                return Ok(0u64);
            }
            students::Entity::find()
                .filter(students::Column::DeletedAt.is_null())
                .filter(students::Column::UnitId.is_in(all_scoped_unit_ids.iter().copied()))
                .count(db)
                .await
        };
        let total_activities_fut = async {
            if all_scoped_unit_ids.is_empty() {
                return Ok(0u64);
            }
            student_activities::Entity::find()
                .filter(student_activities::Column::DeletedAt.is_null())
                .join(JoinType::InnerJoin, student_activities::Relation::Students.def())
                .filter(students::Column::DeletedAt.is_null())
                .filter(students::Column::UnitId.is_in(all_scoped_unit_ids.iter().copied()))
                .select_only()
                .column(student_activities::Column::Id)
                .count(db)
                .await
        };
        let total_candidates_fut = candidates::Entity::find()
            .filter(candidates::Column::DeletedAt.is_null())
            .filter(candidates::Column::InstitutionId.eq(institution_id))
            .count(db);
        let status_groups_fut = async {
            if all_scoped_unit_ids.is_empty() {
                return Ok(Vec::new());
            }
            students::Entity::find()
                .filter(students::Column::DeletedAt.is_null())
                .filter(students::Column::UnitId.is_in(all_scoped_unit_ids.iter().copied()))
                .select_only()
                .column(students::Column::StatusId)
                .column_as(students::Column::Id.count(), "cnt")
                .group_by(students::Column::StatusId)
                .into_tuple::<(Uuid, i64)>()
                .all(db)
                .await
        };
        let status_refs_fut = student_statuses::Entity::find()
            .filter(student_statuses::Column::DeletedAt.is_null())
            .select_only()
            .column(student_statuses::Column::Id)
            .column(student_statuses::Column::Name)
            .into_tuple::<(Uuid, String)>()
            .all(db);

        tokio::try_join!(
            total_students_fut,
            total_activities_fut,
            total_candidates_fut,
            status_groups_fut,
            status_refs_fut,
        )
        .map_err(internal)
    };

    // Per-program scorecard queries (grouped in PostgreSQL via SeaORM)
    let scorecard_fut = async {
        if program_ids.is_empty() {
            return Ok((
                Vec::new(),
                Vec::new(),
                Vec::new(),
                Vec::new(),
                Vec::new(),
                Vec::new(),
                Vec::new(),
                Vec::new(),
            ));
        }

        let prog_st_status = students::Entity::find()
            .filter(students::Column::DeletedAt.is_null())
            .filter(students::Column::UnitId.is_in(program_ids.iter().copied()))
            .select_only()
            .column(students::Column::UnitId)
            .column(students::Column::StatusId)
            .column_as(students::Column::Id.count(), "cnt")
            .group_by(students::Column::UnitId)
            .group_by(students::Column::StatusId)
            .into_tuple::<(Uuid, Uuid, i64)>()
            .all(db);

        let prog_st_ay = students::Entity::find()
            .filter(students::Column::DeletedAt.is_null())
            .filter(students::Column::UnitId.is_in(program_ids.iter().copied()))
            .select_only()
            .column(students::Column::UnitId)
            .column(students::Column::AcademicYearId)
            .column_as(students::Column::Id.count(), "cnt")
            .group_by(students::Column::UnitId)
            .group_by(students::Column::AcademicYearId)
            .into_tuple::<(Uuid, Uuid, i64)>()
            .all(db);

        let prog_courses = courses::Entity::find()
            .filter(courses::Column::DeletedAt.is_null())
            .filter(courses::Column::UnitId.is_in(program_ids.iter().copied()))
            .select_only()
            .column(courses::Column::UnitId)
            .column(courses::Column::TotalCredit)
            .column(courses::Column::LectureCredit)
            .column(courses::Column::PracticeCredit)
            .into_tuple::<(Uuid, f64, f64, f64)>()
            .all(db);

        let prog_curricula = curriculums::Entity::find()
            .filter(curriculums::Column::DeletedAt.is_null())
            .filter(curriculums::Column::UnitId.is_in(program_ids.iter().copied()))
            .select_only()
            .column(curriculums::Column::UnitId)
            .column_as(curriculums::Column::Id.count(), "cnt")
            .group_by(curriculums::Column::UnitId)
            .into_tuple::<(Uuid, i64)>()
            .all(db);

        let prog_staff = staffes::Entity::find()
            .filter(staffes::Column::DeletedAt.is_null())
            .filter(staffes::Column::UnitId.is_in(program_ids.iter().copied()))
            .select_only()
            .column(staffes::Column::UnitId)
            .column_as(staffes::Column::Id.count(), "cnt")
            .group_by(staffes::Column::UnitId)
            .into_tuple::<(Uuid, i64)>()
            .all(db);

        let prog_hb = homebases::Entity::find()
            .filter(homebases::Column::DeletedAt.is_null())
            .filter(homebases::Column::UnitId.is_in(program_ids.iter().copied()))
            .select_only()
            .column(homebases::Column::UnitId)
            .column(homebases::Column::LecturerId)
            .column(homebases::Column::StatusId)
            .into_tuple::<(Uuid, Uuid, Uuid)>()
            .all(db);

        let prog_gpa = student_activities::Entity::find()
            .filter(student_activities::Column::DeletedAt.is_null())
            .filter(student_activities::Column::GrandCumulativeIndex.gt(0.0))
            .join(JoinType::InnerJoin, student_activities::Relation::Students.def())
            .filter(students::Column::DeletedAt.is_null())
            .filter(students::Column::UnitId.is_in(program_ids.iter().copied()))
            .select_only()
            .column(students::Column::UnitId)
            .column(student_activities::Column::UnitActivityId)
            .expr_as(
                Func::sum(Expr::col((
                    student_activities::Entity,
                    student_activities::Column::GrandCumulativeIndex,
                ))),
                "sum_gpa",
            )
            .expr_as(
                Func::count(Expr::col((
                    student_activities::Entity,
                    student_activities::Column::Id,
                ))),
                "cnt",
            )
            .group_by(students::Column::UnitId)
            .group_by(student_activities::Column::UnitActivityId)
            .into_tuple::<(Uuid, Uuid, Option<f64>, i64)>()
            .all(db);

        let ay_ref = academic_years::Entity::find()
            .filter(academic_years::Column::DeletedAt.is_null())
            .select_only()
            .column(academic_years::Column::Id)
            .column(academic_years::Column::Name)
            .column(academic_years::Column::FeederName)
            .into_tuple::<(Uuid, String, String)>()
            .all(db);

        tokio::try_join!(
            prog_st_status,
            prog_st_ay,
            prog_courses,
            prog_curricula,
            prog_staff,
            prog_hb,
            prog_gpa,
            ay_ref,
        )
        .map_err(internal)
    };

    let (trends, demographics, summary_data, scorecard_data) =
        tokio::try_join!(trends_fut, demo_fut, summary_fut, scorecard_fut)?;

    let (total_students_all, total_activities_all, total_candidates_all, status_groups, status_refs) =
        summary_data;
    let (
        prog_st_status,
        prog_st_ay,
        prog_courses,
        prog_curricula,
        prog_staff,
        prog_hb,
        prog_gpa,
        ay_refs,
    ) = scorecard_data;

    // Resolve lecturer statuses + unit activities for GPA ordering in parallel
    let hb_lec_ids: Vec<Uuid> = prog_hb
        .iter()
        .map(|(_, lid, _)| *lid)
        .filter(|id| !id.is_nil())
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();
    let gpa_ua_ids: Vec<Uuid> = prog_gpa
        .iter()
        .map(|(_, uaid, _, _)| *uaid)
        .filter(|id| !id.is_nil())
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();

    let (lec_status_refs, lec_fallback_statuses, ua_rows) = tokio::try_join!(
        async {
            lecturer_statuses::Entity::find()
                .filter(lecturer_statuses::Column::DeletedAt.is_null())
                .select_only()
                .column(lecturer_statuses::Column::Id)
                .column(lecturer_statuses::Column::Name)
                .into_tuple::<(Uuid, String)>()
                .all(db)
                .await
        },
        async {
            if hb_lec_ids.is_empty() {
                return Ok(Vec::new());
            }
            lecturers::Entity::find()
                .filter(lecturers::Column::DeletedAt.is_null())
                .filter(lecturers::Column::Id.is_in(hb_lec_ids))
                .select_only()
                .column(lecturers::Column::Id)
                .column(lecturers::Column::StatusId)
                .into_tuple::<(Uuid, Option<Uuid>)>()
                .all(db)
                .await
        },
        async {
            if gpa_ua_ids.is_empty() {
                return Ok(Vec::new());
            }
            campaign_activities::Entity::find()
                .filter(campaign_activities::Column::DeletedAt.is_null())
                .filter(campaign_activities::Column::Id.is_in(gpa_ua_ids))
                .select_only()
                .column(campaign_activities::Column::Id)
                .column(campaign_activities::Column::AcademicYearId)
                .into_tuple::<(Uuid, Uuid)>()
                .all(db)
                .await
        },
    )
    .map_err(internal)?;

    let status_name_map: HashMap<Uuid, String> = status_refs.into_iter().collect();
    let ay_sort_map: HashMap<Uuid, String> = ay_refs
        .into_iter()
        .map(|(id, name, feeder)| {
            let key = if !feeder.trim().is_empty() { feeder } else { name };
            (id, key)
        })
        .collect();

    // Per-program students & active students
    let mut total_students_by_unit: HashMap<Uuid, i64> = HashMap::new();
    let mut active_students_by_unit: HashMap<Uuid, i64> = HashMap::new();
    let mut has_active_status_by_unit: HashSet<Uuid> = HashSet::new();
    for (uid, st_id, cnt) in prog_st_status {
        *total_students_by_unit.entry(uid).or_insert(0) += cnt;
        let st_name = status_name_map.get(&st_id).map(String::as_str).unwrap_or("");
        if is_active_student_status(st_name) {
            *active_students_by_unit.entry(uid).or_insert(0) += cnt;
            has_active_status_by_unit.insert(uid);
        }
    }

    // Per-program latest academic-year student count
    let mut latest_by_unit: HashMap<Uuid, (String, i64)> = HashMap::new();
    for (uid, ay_id, cnt) in prog_st_ay {
        if cnt <= 0 {
            continue;
        }
        let Some(ay_key) = ay_sort_map.get(&ay_id) else {
            continue;
        };
        latest_by_unit
            .entry(uid)
            .and_modify(|(prev_k, prev_c)| {
                if ay_key > prev_k {
                    *prev_k = ay_key.clone();
                    *prev_c = cnt;
                }
            })
            .or_insert((ay_key.clone(), cnt));
    }

    // Per-program courses, credits, curricula, staff
    let mut course_stats: HashMap<Uuid, (i64, f64)> = HashMap::new();
    for (uid, tot, lec, pra) in prog_courses {
        let eff = if tot > 0.0 { tot } else { lec + pra };
        let entry = course_stats.entry(uid).or_insert((0, 0.0));
        entry.0 += 1;
        entry.1 += eff;
    }
    let curricula_by_unit: HashMap<Uuid, i64> = prog_curricula.into_iter().collect();
    let staff_by_unit: HashMap<Uuid, i64> = prog_staff.into_iter().collect();

    // Per-program unique active homebase lecturers
    let lec_status_names: HashMap<Uuid, String> = lec_status_refs.into_iter().collect();
    let lec_default_status: HashMap<Uuid, Uuid> = lec_fallback_statuses
        .into_iter()
        .filter_map(|(lid, sid)| sid.filter(|id| !id.is_nil()).map(|id| (lid, id)))
        .collect();
    let mut lecturers_by_unit: HashMap<Uuid, HashSet<Uuid>> = HashMap::new();
    for (uid, lid, hb_sid) in prog_hb {
        if lid.is_nil() {
            continue;
        }
        let eff_sid = if !hb_sid.is_nil() {
            Some(hb_sid)
        } else {
            lec_default_status.get(&lid).copied()
        };
        let status_name = eff_sid
            .and_then(|sid| lec_status_names.get(&sid))
            .map(String::as_str)
            .unwrap_or("");
        if !is_inactive_lecturer_status(status_name) {
            lecturers_by_unit.entry(uid).or_default().insert(lid);
        }
    }

    // Per-program latest & previous positive GPA across academic years
    let ua_to_ay: HashMap<Uuid, Uuid> = ua_rows.into_iter().collect();
    let mut unit_ay_gpa: HashMap<Uuid, BTreeMap<String, (f64, i64)>> = HashMap::new();
    for (uid, uaid, sum_gpa, cnt) in prog_gpa {
        if cnt <= 0 {
            continue;
        }
        if let Some(ay_id) = ua_to_ay.get(&uaid)
            && let Some(ay_key) = ay_sort_map.get(ay_id)
        {
            let entry = unit_ay_gpa
                .entry(uid)
                .or_default()
                .entry(ay_key.clone())
                .or_insert((0.0, 0));
            entry.0 += sum_gpa.unwrap_or(0.0);
            entry.1 += cnt;
        }
    }
    let mut gpa_by_unit: HashMap<Uuid, (Option<f64>, Option<f64>)> = HashMap::new();
    for (uid, by_ay) in unit_ay_gpa {
        let pos: Vec<f64> = by_ay
            .into_values()
            .filter_map(|(s, c)| (c > 0 && s > 0.0).then(|| round2(s / c as f64)))
            .collect();
        let latest = pos.last().copied();
        let prev = (pos.len() > 1).then(|| pos[pos.len() - 2]);
        gpa_by_unit.insert(uid, (latest, prev));
    }

    // Assemble per-program scorecards
    let mut programs: Vec<InstitutionProgramScorecard> = programs_meta
        .into_iter()
        .map(|p| {
            let students = total_students_by_unit.get(&p.id).copied().unwrap_or(0);
            let active_students = if has_active_status_by_unit.contains(&p.id) {
                active_students_by_unit.get(&p.id).copied().unwrap_or(0)
            } else {
                students
            };
            let latest_students = latest_by_unit.get(&p.id).map_or(0, |(_, c)| *c);
            let (courses_cnt, raw_credits) = course_stats.get(&p.id).copied().unwrap_or((0, 0.0));
            let curricula = curricula_by_unit.get(&p.id).copied().unwrap_or(0);
            let staff = staff_by_unit.get(&p.id).copied().unwrap_or(0);
            let lecturers_cnt = lecturers_by_unit.get(&p.id).map_or(0, |s| s.len() as i64);
            let (gpa, gpa_prev) = gpa_by_unit.get(&p.id).copied().unwrap_or((None, None));
            let student_lecturer_ratio = (lecturers_cnt > 0 && active_students > 0)
                .then(|| round1(active_students as f64 / lecturers_cnt as f64));

            InstitutionProgramScorecard {
                id: p.id,
                name: p.name,
                code: p.code,
                education: p.education,
                parent: p.parent,
                active: p.active,
                feeder_synced: p.feeder_synced,
                loaded: true,
                students,
                active_students,
                latest_students,
                courses: courses_cnt,
                credits: round2(raw_credits),
                curricula,
                staff,
                gpa,
                gpa_prev,
                lecturers: lecturers_cnt,
                student_lecturer_ratio,
            }
        })
        .collect();
    programs.sort_by(|a, b| b.students.cmp(&a.students).then_with(|| a.name.cmp(&b.name)));

    // Institution totals
    let total_prog_students: i64 = programs.iter().map(|p| p.students).sum();
    let total_active_students: i64 = programs.iter().map(|p| p.active_students).sum();
    let total_lecturers: i64 = programs.iter().map(|p| p.lecturers).sum();
    let total_courses: i64 = programs.iter().map(|p| p.courses).sum();
    let total_credits: f64 = round2(programs.iter().map(|p| p.credits).sum());
    let total_curricula: i64 = programs.iter().map(|p| p.curricula).sum();
    let total_staff: i64 = programs.iter().map(|p| p.staff).sum();

    let gpas: Vec<f64> = programs.iter().filter_map(|p| p.gpa).collect();
    let unweighted_gpa = (!gpas.is_empty()).then(|| gpas.iter().sum::<f64>() / gpas.len() as f64);
    let weighted_num: f64 = programs
        .iter()
        .filter_map(|p| p.gpa.filter(|_| p.students > 0).map(|g| g * p.students as f64))
        .sum();
    let weighted_den: i64 = programs
        .iter()
        .filter(|p| p.gpa.is_some() && p.students > 0)
        .map(|p| p.students)
        .sum();
    let weighted_gpa = if weighted_den > 0 {
        Some(weighted_num / weighted_den as f64)
    } else {
        unweighted_gpa
    };

    let totals = InstitutionTotalsChart {
        programs: programs.len() as i64,
        active: programs.iter().filter(|p| p.active).count() as i64,
        feeder_synced: programs.iter().filter(|p| p.feeder_synced).count() as i64,
        students: total_prog_students,
        active_students: total_active_students,
        courses: total_courses,
        credits: total_credits,
        curricula: total_curricula,
        staff: total_staff,
        lecturers: total_lecturers,
        student_lecturer_ratio: (total_lecturers > 0 && total_active_students > 0)
            .then(|| round1(total_active_students as f64 / total_lecturers as f64)),
        gpa: unweighted_gpa,
        weighted_gpa,
    };

    // Summary slices
    let students_by_unit: Vec<ChartSlice> = programs
        .iter()
        .filter(|p| p.students > 0)
        .map(|p| ChartSlice {
            name: p.name.clone(),
            value: p.students as f64,
        })
        .collect();
    let mut by_status_map: HashMap<String, i64> = HashMap::new();
    for (st_id, cnt) in status_groups {
        if cnt > 0
            && let Some(name) = status_name_map.get(&st_id)
        {
            *by_status_map.entry(name.clone()).or_insert(0) += cnt;
        }
    }

    let summary = InstitutionSummaryChart {
        units: all_scoped_unit_ids.len() as i64,
        students: total_students_all as i64,
        activities: total_activities_all as i64,
        candidates: total_candidates_all as i64,
        students_by_unit: sort_slices(students_by_unit),
        students_by_status: slices_from_map(by_status_map),
    };

    // Trend lines
    let student_trend = line_from_tuples(&trends.x_axis, &trends.student_by_status);
    let registrant_trend = line_from_tuples(&trends.x_axis, &trends.student_by_gender);
    let religion_trend = line_from_tuples(&trends.x_axis, &trends.student_by_religion);
    let gpa_trend = trim_trailing_empty(
        (!trends.x_axis.is_empty() && trends.avg_gpa_by_year.iter().any(|&v| v > 0.0)).then(|| {
            ChartLineData {
                categories: trends.x_axis.clone(),
                series: vec![ChartLineSeries {
                    name: "IPK".to_string(),
                    values: trends.avg_gpa_by_year.clone(),
                }],
            }
        }),
    );

    Ok(Json(InstitutionChartResponse {
        institution_id,
        institution_name,
        failed: 0,
        summary,
        totals,
        student_trend,
        registrant_trend,
        gpa_trend,
        religion_trend,
        student_regions: trends.student_regions,
        lecturer_groups: trends.lecturer_groups,
        lecturer_ranks: trends.lecturer_ranks,
        course_categories: trends.course_categories,
        programs,
        demographics,
    }))
}
