use std::collections::{BTreeMap, HashMap, HashSet};

use chrono::NaiveDateTime;
use salvo::prelude::*;
use sea_orm::{
    ColumnTrait, Condition, DatabaseConnection, EntityTrait, JoinType, ModelTrait, PaginatorTrait,
    QueryFilter, QuerySelect, RelationTrait,
};
use uuid::Uuid;

use crate::controllers::chart::common::{
    UNKNOWN_KEY, clean_label, fetch_core_unit_trends, fetch_student_demographics, internal,
    is_non_nil, median_f64, round1, round2, slices_from_map,
};
use crate::dtos::chart::{
    ChartLineData, ChartLineSeries, ChartSlice, CourseCreditMixItem, CourseQualitySummary,
    CourseReadinessItem, GpaSummary, GpaTierItem, LecturerHomebaseSummary, OperationsFunnel,
    OperationsSummary, UnitChartResponse, UnitDeepChartData,
};
use crate::dtos::institution::master::units::{
    BarEncode, BarSeriesItem, ChartGrid, ChartLegend, ChartLineSeriesItem, ChartTooltip,
    ChartXAxisCategory, ChartYAxisValue, PieDataItem, PieEmphasis, PieItemStyle, PieLabel,
    PieLabelLine, PieLegend, PieSeriesItem, RegencyDataset, RegencyGrid, RegencyXAxis,
    RegencyYAxis, UnitDashboardAcademicYearChart, UnitDashboardCourseCategoryDistribution,
    UnitDashboardMatakuliah, UnitDashboardPieChart, UnitDashboardResponse,
    UnitDashboardStudentRegencyDistribution, UnitResponse,
};
use crate::models::academic::campaign::transaction::{activities, class_codes, teaches};
use crate::models::academic::course::master::{courses, curriculums};
use crate::models::academic::general::reference::academic_years;
use crate::models::academic::lecturer::master::lecturers;
use crate::models::academic::lecturer::reference::{
    contracts as lecturer_contracts, statuses as lecturer_statuses,
};
use crate::models::academic::lecturer::transaction::homebases;
use crate::models::academic::student::campaign::{detail_activities, student_activities};
use crate::models::academic::student::master::students;
use crate::models::academic::student::reference::{
    finances, registrations, selection_types, statuses as student_statuses,
};
use crate::models::institution::master::{employees, institutions, staffes, units as unit_entity};
use crate::models::institution::reference::unit_types;
use crate::models::literate::educations;
use crate::services::auth::data_scope::DataScope;

fn build_line_chart_option(
    x_axis: &[String],
    series: Vec<(String, Vec<f64>)>,
) -> UnitDashboardAcademicYearChart {
    let legend_data = series.iter().map(|(name, _)| name.clone()).collect();
    let series_items = series
        .into_iter()
        .map(|(name, data)| ChartLineSeriesItem {
            name,
            series_type: "line".to_string(),
            data,
            smooth: Some(true),
        })
        .collect();

    UnitDashboardAcademicYearChart {
        tooltip: ChartTooltip {
            trigger: "axis".to_string(),
        },
        legend: ChartLegend {
            data: legend_data,
            top: None,
            bottom: Some("0".to_string()),
            left: None,
        },
        grid: ChartGrid {
            left: Some("3%".to_string()),
            right: Some("4%".to_string()),
            bottom: Some("12%".to_string()),
            contain_label: true,
        },
        x_axis: ChartXAxisCategory {
            axis_type: "category".to_string(),
            boundary_gap: false,
            data: x_axis.to_vec(),
        },
        y_axis: ChartYAxisValue {
            axis_type: "value".to_string(),
        },
        series: series_items,
    }
}

fn build_pie_chart_option(series_name: &str, slices: &[ChartSlice]) -> UnitDashboardPieChart {
    let data = slices
        .iter()
        .map(|s| PieDataItem {
            name: s.name.clone(),
            value: s.value as i64,
        })
        .collect();
    UnitDashboardPieChart {
        tooltip: ChartTooltip {
            trigger: "item".to_string(),
        },
        legend: PieLegend {
            top: "5%".to_string(),
            left: "center".to_string(),
        },
        series: vec![PieSeriesItem {
            name: series_name.to_string(),
            series_type: "pie".to_string(),
            radius: vec!["40%".to_string(), "70%".to_string()],
            avoid_label_overlap: false,
            item_style: PieItemStyle {
                border_radius: 10,
                border_color: "#fff".to_string(),
                border_width: 2,
            },
            label: PieLabel {
                show: false,
                position: None,
                font_size: None,
                font_weight: None,
            },
            emphasis: PieEmphasis {
                label: PieLabel {
                    show: true,
                    font_size: Some(20),
                    font_weight: Some("bold".to_string()),
                    position: Some("center".to_string()),
                },
            },
            label_line: PieLabelLine { show: false },
            data,
        }],
    }
}

async fn group_unit_students_by<C: ColumnTrait>(
    db: &DatabaseConnection,
    unit_id: Uuid,
    col: C,
) -> Result<Vec<(Uuid, i64)>, StatusError> {
    students::Entity::find()
        .filter(students::Column::DeletedAt.is_null())
        .filter(students::Column::UnitId.eq(unit_id))
        .select_only()
        .column(col)
        .column_as(students::Column::Id.count(), "cnt")
        .group_by(col)
        .into_tuple::<(Uuid, i64)>()
        .all(db)
        .await
        .map_err(internal)
}

/// Optimized unit (study program) chart endpoint using pure SeaORM `GROUP BY` and projected
/// queries executed in parallel (zero raw SQL).
#[endpoint(tags("Charts"), status_codes(200, 400, 404, 500), parameters(("unit_id" = uuid::Uuid, Path)))]
pub async fn overview(
    req: &mut Request,
    depot: &mut Depot,
) -> Result<Json<UnitChartResponse>, StatusError> {
    let db = depot
        .get_typed::<DatabaseConnection>()
        .map_err(|_| StatusError::internal_server_error().brief("Database connection missing"))?;

    let id_str = req
        .param::<String>("unit_id")
        .or_else(|| req.param::<String>("id"))
        .ok_or_else(|| StatusError::bad_request().brief("Missing parameter unit_id"))?;
    let unit_id = Uuid::parse_str(&id_str)
        .map_err(|_| StatusError::bad_request().brief("Invalid UUID format"))?;

    let scope = DataScope::resolve(db, depot).await?;
    if !scope.allows_unit(unit_id) {
        return Err(StatusError::not_found().brief("Unit not found"));
    }

    let unit_item = unit_entity::Entity::find_by_id(unit_id)
        .filter(unit_entity::Column::DeletedAt.is_null())
        .one(db)
        .await
        .map_err(internal)?
        .ok_or_else(|| StatusError::not_found().brief("Unit not found"))?;

    let unit_slice = [unit_id];

    // Group 1: Unit metadata, relations, staffes, curriculum count
    let meta_fut = async {
        let ut_fut = unit_item
            .find_related(unit_types::Entity)
            .filter(unit_types::Column::DeletedAt.is_null())
            .one(db);
        let inst_fut = unit_item
            .find_related(institutions::Entity)
            .filter(institutions::Column::DeletedAt.is_null())
            .one(db);
        let edu_fut = unit_item
            .find_related(educations::Entity)
            .filter(educations::Column::DeletedAt.is_null())
            .one(db);
        let parent_fut = async {
            if let Some(pid) = unit_item.parent_id {
                unit_entity::Entity::find_by_id(pid)
                    .filter(unit_entity::Column::DeletedAt.is_null())
                    .one(db)
                    .await
            } else {
                Ok(None)
            }
        };
        let staff_fut = async {
            let models = unit_item
                .find_related(staffes::Entity)
                .filter(staffes::Column::DeletedAt.is_null())
                .all(db)
                .await?;
            let emp_ids: Vec<Uuid> = models
                .iter()
                .map(|s| s.employee_id)
                .filter(|id| !id.is_nil())
                .collect::<HashSet<_>>()
                .into_iter()
                .collect();
            let emp_map: HashMap<Uuid, (String, String)> = if emp_ids.is_empty() {
                HashMap::new()
            } else {
                employees::Entity::find()
                    .filter(employees::Column::Id.is_in(emp_ids))
                    .filter(employees::Column::DeletedAt.is_null())
                    .select_only()
                    .column(employees::Column::Id)
                    .column(employees::Column::Code)
                    .column(employees::Column::Name)
                    .into_tuple::<(Uuid, String, String)>()
                    .all(db)
                    .await?
                    .into_iter()
                    .map(|(id, code, name)| (id, (code, name)))
                    .collect()
            };
            Ok::<_, sea_orm::DbErr>(
                models
                    .into_iter()
                    .map(|s| {
                        let emp = emp_map.get(&s.employee_id);
                        crate::dtos::institution::master::staffes::StaffResponse {
                            id: s.id,
                            code: s.code.or_else(|| emp.map(|(c, _)| c.clone())),
                            name: s.name.or_else(|| emp.map(|(_, n)| n.clone())),
                            decree_number: s.decree_number,
                            decree_date: s.decree_date,
                            start_date: s.start_date,
                            end_date: s.end_date,
                            employee_id: s.employee_id,
                            unit_id: s.unit_id,
                            position_type_id: s.position_type_id,
                            created_at: s.created_at,
                            updated_at: s.updated_at,
                            deleted_at: s.deleted_at,
                            sync_at: s.sync_at,
                            created_by: s.created_by,
                            updated_by: s.updated_by,
                        }
                    })
                    .collect::<Vec<_>>(),
            )
        };
        let curr_cnt_fut = curriculums::Entity::find()
            .filter(curriculums::Column::UnitId.eq(unit_id))
            .filter(curriculums::Column::DeletedAt.is_null())
            .count(db);

        tokio::try_join!(ut_fut, inst_fut, edu_fut, parent_fut, staff_fut, curr_cnt_fut)
            .map_err(internal)
    };

    // Group 2: DB-side GROUP BY for student dimensions + reference name maps
    let student_dims_fut = async {
        let (g_status, g_cohort, g_sel, g_reg, g_curr) = tokio::try_join!(
            group_unit_students_by(db, unit_id, students::Column::StatusId),
            group_unit_students_by(db, unit_id, students::Column::AcademicYearId),
            group_unit_students_by(db, unit_id, students::Column::SelectionTypeId),
            group_unit_students_by(db, unit_id, students::Column::RegistrationId),
            group_unit_students_by(db, unit_id, students::Column::CurriculumId),
        )?;

        let (r_status, r_ay, r_sel, r_reg, r_curr) = tokio::try_join!(
            student_statuses::Entity::find()
                .filter(student_statuses::Column::DeletedAt.is_null())
                .select_only()
                .column(student_statuses::Column::Id)
                .column(student_statuses::Column::Name)
                .into_tuple::<(Uuid, String)>()
                .all(db),
            academic_years::Entity::find()
                .filter(academic_years::Column::DeletedAt.is_null())
                .select_only()
                .column(academic_years::Column::Id)
                .column(academic_years::Column::Name)
                .column(academic_years::Column::FeederName)
                .into_tuple::<(Uuid, String, String)>()
                .all(db),
            selection_types::Entity::find()
                .filter(selection_types::Column::DeletedAt.is_null())
                .select_only()
                .column(selection_types::Column::Id)
                .column(selection_types::Column::Name)
                .into_tuple::<(Uuid, String)>()
                .all(db),
            registrations::Entity::find()
                .filter(registrations::Column::DeletedAt.is_null())
                .select_only()
                .column(registrations::Column::Id)
                .column(registrations::Column::Name)
                .into_tuple::<(Uuid, String)>()
                .all(db),
            curriculums::Entity::find()
                .filter(curriculums::Column::DeletedAt.is_null())
                .filter(curriculums::Column::UnitId.eq(unit_id))
                .select_only()
                .column(curriculums::Column::Id)
                .column(curriculums::Column::Name)
                .into_tuple::<(Uuid, String)>()
                .all(db),
        )
        .map_err(internal)?;

        let map_grouped = |rows: Vec<(Uuid, i64)>, ref_map: &HashMap<Uuid, String>| -> Vec<ChartSlice> {
            let mut acc: HashMap<String, i64> = HashMap::new();
            for (rid, cnt) in rows {
                let lbl = clean_label(ref_map.get(&rid).map(String::as_str));
                *acc.entry(lbl).or_insert(0) += cnt;
            }
            slices_from_map(acc)
        };

        let status_map: HashMap<Uuid, String> = r_status.into_iter().collect();
        let ay_map: HashMap<Uuid, String> = r_ay
            .into_iter()
            .map(|(id, name, feeder)| (id, if !name.trim().is_empty() { name } else { feeder }))
            .collect();
        let sel_map: HashMap<Uuid, String> = r_sel.into_iter().collect();
        let reg_map: HashMap<Uuid, String> = r_reg.into_iter().collect();
        let curr_map: HashMap<Uuid, String> = r_curr.into_iter().collect();

        let by_status = map_grouped(g_status, &status_map);
        let mut by_cohort = map_grouped(g_cohort, &ay_map);
        by_cohort.sort_by(|a, b| match (a.name == UNKNOWN_KEY, b.name == UNKNOWN_KEY) {
            (true, false) => std::cmp::Ordering::Greater,
            (false, true) => std::cmp::Ordering::Less,
            _ => a.name.cmp(&b.name),
        });
        let by_selection_type = map_grouped(g_sel, &sel_map);
        let by_registration_type = map_grouped(g_reg, &reg_map);
        let by_curriculum = map_grouped(g_curr, &curr_map);

        Ok::<_, StatusError>((
            by_status,
            by_cohort,
            by_selection_type,
            by_registration_type,
            by_curriculum,
            status_map,
            ay_map,
        ))
    };

    // Group 3: Student activities (for GPA tiers, IPS vs IPK trend, SKS load, activity status, financing)
    let activities_fut = async {
        let sa_fut = student_activities::Entity::find()
            .filter(student_activities::Column::DeletedAt.is_null())
            .join(JoinType::InnerJoin, student_activities::Relation::Students.def())
            .filter(students::Column::DeletedAt.is_null())
            .filter(students::Column::UnitId.eq(unit_id))
            .select_only()
            .column(student_activities::Column::StudentId)
            .column(student_activities::Column::UnitActivityId)
            .column(student_activities::Column::StatusId)
            .column(student_activities::Column::FinanceId)
            .column(student_activities::Column::CumulativeIndex)
            .column(student_activities::Column::GrandCumulativeIndex)
            .column(student_activities::Column::TotalCredit)
            .column(student_activities::Column::GrandTotalCredit)
            .into_tuple::<(
                Uuid,
                Uuid,
                Uuid,
                Option<Uuid>,
                f64,
                f64,
                Option<f64>,
                Option<f64>,
            )>()
            .all(db);

        let fin_fut = finances::Entity::find()
            .filter(finances::Column::DeletedAt.is_null())
            .select_only()
            .column(finances::Column::Id)
            .column(finances::Column::Name)
            .into_tuple::<(Uuid, String)>()
            .all(db);

        let ua_fut = activities::Entity::find()
            .filter(activities::Column::DeletedAt.is_null())
            .filter(activities::Column::UnitId.eq(unit_id))
            .select_only()
            .column(activities::Column::Id)
            .column(activities::Column::Name)
            .column(activities::Column::AcademicYearId)
            .column(activities::Column::StudentTarget)
            .column(activities::Column::CandidateNumber)
            .column(activities::Column::CandidatePass)
            .column(activities::Column::BecameStudent)
            .column(activities::Column::TransferStudent)
            .into_tuple::<(Uuid, String, Uuid, i32, i32, i32, i32, i32)>()
            .all(db);

        tokio::try_join!(sa_fut, fin_fut, ua_fut).map_err(internal)
    };

    // Group 4: Courses quality + teaching classes & enrolled count + homebase lecturers
    let courses_ops_hb_fut = async {
        let courses_q = courses::Entity::find()
            .filter(courses::Column::DeletedAt.is_null())
            .filter(courses::Column::UnitId.eq(unit_id))
            .select_only()
            .column(courses::Column::Id)
            .column(courses::Column::TotalCredit)
            .column(courses::Column::LectureCredit)
            .column(courses::Column::PracticeCredit)
            .column(courses::Column::FieldPracticeCredit)
            .column(courses::Column::SimulationCredit)
            .column(courses::Column::HasSyllabus)
            .column(courses::Column::HasMaterial)
            .column(courses::Column::HasPractice)
            .column(courses::Column::HasDictation)
            .column(courses::Column::HasUnit)
            .column(courses::Column::FeederCourseId)
            .into_tuple::<(
                Uuid,
                f64,
                f64,
                f64,
                f64,
                f64,
                bool,
                bool,
                bool,
                bool,
                bool,
                Option<Uuid>,
            )>()
            .all(db);

        let cc_ids_q = class_codes::Entity::find()
            .filter(class_codes::Column::DeletedAt.is_null())
            .filter(class_codes::Column::UnitId.eq(unit_id))
            .select_only()
            .column(class_codes::Column::Id)
            .into_tuple::<Uuid>()
            .all(db);

        let hb_q = homebases::Entity::find()
            .filter(homebases::Column::DeletedAt.is_null())
            .filter(homebases::Column::UnitId.eq(unit_id))
            .select_only()
            .column(homebases::Column::LecturerId)
            .column(homebases::Column::ContractId)
            .column(homebases::Column::StatusId)
            .column(homebases::Column::UpdatedAt)
            .column(homebases::Column::CreatedAt)
            .into_tuple::<(Uuid, Uuid, Uuid, Option<NaiveDateTime>, Option<NaiveDateTime>)>()
            .all(db);

        let contracts_q = lecturer_contracts::Entity::find()
            .filter(lecturer_contracts::Column::DeletedAt.is_null())
            .select_only()
            .column(lecturer_contracts::Column::Id)
            .column(lecturer_contracts::Column::Name)
            .into_tuple::<(Uuid, String)>()
            .all(db);

        let lec_statuses_q = lecturer_statuses::Entity::find()
            .filter(lecturer_statuses::Column::DeletedAt.is_null())
            .select_only()
            .column(lecturer_statuses::Column::Id)
            .column(lecturer_statuses::Column::Name)
            .into_tuple::<(Uuid, String)>()
            .all(db);

        tokio::try_join!(courses_q, cc_ids_q, hb_q, contracts_q, lec_statuses_q).map_err(internal)
    };

    let (
        meta,
        trends,
        demo,
        student_dims,
        act_bundle,
        courses_ops_hb,
    ) = tokio::try_join!(
        meta_fut,
        fetch_core_unit_trends(db, &unit_slice),
        fetch_student_demographics(db, &unit_slice),
        student_dims_fut,
        activities_fut,
        courses_ops_hb_fut,
    )?;

    let (unit_type_model, institution_model, education_model, parent_model, staffes, total_curriculum_u64) = meta;
    let total_curriculum = total_curriculum_u64 as i64;
    let (by_status, by_cohort, by_selection_type, by_registration_type, by_curriculum, status_map, ay_map) =
        student_dims;
    let (sa_rows, fin_rows, ua_rows) = act_bundle;
    let (course_rows, cc_ids, hb_rows, contract_rows, lec_status_rows) = courses_ops_hb;

    // Resolve teaches for this unit + enrolled count + lecturer fallback status/contract in parallel
    let unit_course_ids: Vec<Uuid> = course_rows.iter().map(|r| r.0).collect();
    let unit_act_ids: Vec<Uuid> = ua_rows.iter().map(|r| r.0).collect();
    let hb_lec_ids: Vec<Uuid> = hb_rows
        .iter()
        .map(|r| r.0)
        .filter(|id| !id.is_nil())
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();

    // Also resolve any extra unit_activity_ids referenced by student_activities from other units (transfer/history)
    let known_ua_ids: HashSet<Uuid> = unit_act_ids.iter().copied().collect();
    let missing_ua_ids: Vec<Uuid> = sa_rows
        .iter()
        .map(|r| r.1)
        .filter(|id| !id.is_nil() && !known_ua_ids.contains(id))
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();

    let teaches_fut = async {
        let mut cond = Condition::any();
        let mut has_any = false;
        if !cc_ids.is_empty() {
            cond = cond.add(teaches::Column::ClassCodeId.is_in(cc_ids));
            has_any = true;
        }
        if !unit_act_ids.is_empty() {
            cond = cond.add(teaches::Column::ActivityId.is_in(unit_act_ids));
            has_any = true;
        }
        if !unit_course_ids.is_empty() {
            cond = cond.add(teaches::Column::CourseId.is_in(unit_course_ids));
            has_any = true;
        }
        if !has_any {
            return Ok((0i64, 0i64, 0i64, 0i64));
        }
        let rows = teaches::Entity::find()
            .filter(teaches::Column::DeletedAt.is_null())
            .filter(cond)
            .select_only()
            .column(teaches::Column::Id)
            .column(teaches::Column::IsLock)
            .into_tuple::<(Uuid, Option<bool>)>()
            .all(db)
            .await?;
        let total = rows.len() as i64;
        let locked = rows.iter().filter(|(_, l)| l.unwrap_or(false)).count() as i64;
        let open = total - locked;
        let teach_ids: Vec<Uuid> = rows.into_iter().map(|(id, _)| id).collect();
        let enrolled = if teach_ids.is_empty() {
            0
        } else {
            detail_activities::Entity::find()
                .filter(detail_activities::Column::DeletedAt.is_null())
                .filter(detail_activities::Column::TeachId.is_in(teach_ids))
                .count(db)
                .await? as i64
        };
        Ok::<_, sea_orm::DbErr>((total, locked, open, enrolled))
    };

    let hb_lecs_fut = async {
        if hb_lec_ids.is_empty() {
            return Ok(Vec::new());
        }
        lecturers::Entity::find()
            .filter(lecturers::Column::DeletedAt.is_null())
            .filter(lecturers::Column::Id.is_in(hb_lec_ids))
            .select_only()
            .column(lecturers::Column::Id)
            .column(lecturers::Column::ContractId)
            .column(lecturers::Column::StatusId)
            .into_tuple::<(Uuid, Option<Uuid>, Option<Uuid>)>()
            .all(db)
            .await
    };

    let extra_ua_fut = async {
        if missing_ua_ids.is_empty() {
            return Ok(Vec::new());
        }
        activities::Entity::find()
            .filter(activities::Column::DeletedAt.is_null())
            .filter(activities::Column::Id.is_in(missing_ua_ids))
            .select_only()
            .column(activities::Column::Id)
            .column(activities::Column::Name)
            .column(activities::Column::AcademicYearId)
            .into_tuple::<(Uuid, String, Uuid)>()
            .all(db)
            .await
    };

    let ((total_classes, locked_classes, open_classes, total_class_enrolled), hb_lecs, extra_ua) =
        tokio::try_join!(teaches_fut, hb_lecs_fut, extra_ua_fut).map_err(internal)?;

    // Build CourseQualitySummary
    let total_courses = course_rows.len() as i64;
    let mut sum_credits = 0.0f64;
    let mut sum_lec = 0.0f64;
    let mut sum_pra = 0.0f64;
    let mut sum_fld = 0.0f64;
    let mut sum_sim = 0.0f64;
    let mut weight_counts = [0i64; 5];
    let mut c_syllabus = 0i64;
    let mut c_material = 0i64;
    let mut c_practice = 0i64;
    let mut c_dictation = 0i64;
    let mut c_unit = 0i64;
    let mut c_feeder = 0i64;

    for (_, tot, lec, pra, fld, sim, has_syl, has_mat, has_pra, has_dic, has_u, feeder_cid) in course_rows {
        let lec = lec.max(0.0);
        let pra = pra.max(0.0);
        let fld = fld.max(0.0);
        let sim = sim.max(0.0);
        let eff = if tot > 0.0 { tot } else { lec + pra + fld + sim };
        sum_credits += eff;
        sum_lec += lec;
        sum_pra += pra;
        sum_fld += fld;
        sum_sim += sim;
        if eff > 0.0 {
            let rounded = eff.round() as i64;
            let idx = match rounded {
                ..=1 => 0,
                2 => 1,
                3 => 2,
                4 => 3,
                _ => 4,
            };
            weight_counts[idx] += 1;
        }
        if has_syl { c_syllabus += 1; }
        if has_mat { c_material += 1; }
        if has_pra { c_practice += 1; }
        if has_dic { c_dictation += 1; }
        if has_u { c_unit += 1; }
        if is_non_nil(feeder_cid) { c_feeder += 1; }
    }

    let course_pct = |cnt: i64| -> f64 {
        if total_courses > 0 {
            round1((cnt as f64 / total_courses as f64) * 100.0)
        } else {
            0.0
        }
    };
    const WEIGHT_LABELS: [&str; 5] = ["1 SKS", "2 SKS", "3 SKS", "4 SKS", "5+ SKS"];
    let by_credit_weight: Vec<ChartSlice> = WEIGHT_LABELS
        .into_iter()
        .zip(weight_counts)
        .filter(|(_, v)| *v > 0)
        .map(|(name, v)| ChartSlice {
            name: name.to_string(),
            value: v as f64,
        })
        .collect();
    let credit_mix: Vec<CourseCreditMixItem> = [
        ("lecture", round1(sum_lec)),
        ("practice", round1(sum_pra)),
        ("fieldPractice", round1(sum_fld)),
        ("simulation", round1(sum_sim)),
    ]
    .into_iter()
    .filter(|(_, v)| *v > 0.0)
    .map(|(key, value)| CourseCreditMixItem {
        key: key.to_string(),
        value,
    })
    .collect();
    let readiness: Vec<CourseReadinessItem> = if total_courses > 0 {
        [
            ("syllabus", c_syllabus),
            ("material", c_material),
            ("practice", c_practice),
            ("dictation", c_dictation),
            ("unit", c_unit),
            ("feeder", c_feeder),
        ]
        .into_iter()
        .map(|(key, count)| CourseReadinessItem {
            key: key.to_string(),
            count,
            pct: course_pct(count),
        })
        .collect()
    } else {
        Vec::new()
    };

    let courses_summary = CourseQualitySummary {
        total_courses,
        total_credits: round1(sum_credits),
        avg_credits_per_course: (total_courses > 0).then(|| round1(sum_credits / total_courses as f64)),
        by_credit_weight,
        credit_mix,
        readiness,
        feeder_synced: c_feeder,
        feeder_sync_pct: course_pct(c_feeder),
    };

    // Build OperationsSummary + unit_activity year lookup
    let mut ua_year_label: HashMap<Uuid, String> = HashMap::new();
    let total_campaigns = ua_rows.len() as i64;
    let mut target = 0i64;
    let mut candidates = 0i64;
    let mut passed = 0i64;
    let mut enrolled = 0i64;
    let mut transfer = 0i64;
    for (uaid, ua_name, ay_id, st, cn, cp, bs, ts) in ua_rows {
        target += st.max(0) as i64;
        candidates += cn.max(0) as i64;
        passed += cp.max(0) as i64;
        enrolled += bs.max(0) as i64;
        transfer += ts.max(0) as i64;
        let lbl = ay_map
            .get(&ay_id)
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| ua_name.trim().to_string());
        ua_year_label.insert(uaid, lbl);
    }
    for (uaid, ua_name, ay_id) in extra_ua {
        let lbl = ay_map
            .get(&ay_id)
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| ua_name.trim().to_string());
        ua_year_label.insert(uaid, lbl);
    }

    let operations = OperationsSummary {
        total_campaigns,
        total_classes,
        locked_classes,
        open_classes,
        total_class_enrolled,
        funnel: (target + candidates + passed + enrolled + transfer > 0).then_some(OperationsFunnel {
            target,
            candidates,
            passed,
            enrolled,
            transfer,
        }),
    };

    // Build GPA, SKS, activityStatus, financing from student_activities
    let fin_map: HashMap<Uuid, String> = fin_rows.into_iter().collect();
    let mut act_status_map: HashMap<String, i64> = HashMap::new();
    let mut financing_map: HashMap<String, i64> = HashMap::new();
    let mut latest_by_student: HashMap<Uuid, (String, f64, f64)> = HashMap::new();
    let mut sem_sks_vals: Vec<f64> = Vec::new();
    let mut sks_buckets_cnt = [0i64; 5];
    let mut ips_ipk_acc: BTreeMap<String, (f64, i64, f64, i64)> = BTreeMap::new();

    for (sid, uaid, st_id, fin_id, ips, ipk, total_cr, grand_cr) in sa_rows {
        let st_lbl = clean_label(status_map.get(&st_id).map(String::as_str));
        *act_status_map.entry(st_lbl).or_insert(0) += 1;

        if let Some(fid) = fin_id {
            let fin_lbl = clean_label(fin_map.get(&fid).map(String::as_str));
            if fin_lbl != UNKNOWN_KEY {
                *financing_map.entry(fin_lbl).or_insert(0) += 1;
            }
        }

        let year_key = ua_year_label
            .get(&uaid)
            .filter(|s| !s.is_empty())
            .cloned()
            .unwrap_or_else(|| UNKNOWN_KEY.to_string());

        let sem_sks = total_cr.unwrap_or(0.0);
        let grand_sks = grand_cr.unwrap_or(0.0);
        if sem_sks > 0.0 && sem_sks <= 40.0 {
            sem_sks_vals.push(sem_sks);
            let b_idx = if sem_sks < 12.0 {
                0
            } else if sem_sks <= 17.0 {
                1
            } else if sem_sks <= 20.0 {
                2
            } else if sem_sks <= 24.0 {
                3
            } else {
                4
            };
            sks_buckets_cnt[b_idx] += 1;
        }

        if ipk > 0.0 && ipk <= 4.01 {
            latest_by_student
                .entry(sid)
                .and_modify(|prev| {
                    if year_key >= prev.0 {
                        *prev = (year_key.clone(), ipk, grand_sks);
                    }
                })
                .or_insert((year_key.clone(), ipk, grand_sks));
        }

        if year_key != UNKNOWN_KEY && ((ips > 0.0 && ips <= 4.01) || (ipk > 0.0 && ipk <= 4.01)) {
            let acc = ips_ipk_acc.entry(year_key).or_insert((0.0, 0, 0.0, 0));
            if ips > 0.0 && ips <= 4.01 {
                acc.0 += ips;
                acc.1 += 1;
            }
            if ipk > 0.0 && ipk <= 4.01 {
                acc.2 += ipk;
                acc.3 += 1;
            }
        }
    }

    let mut ipks: Vec<f64> = latest_by_student.values().map(|(_, ipk, _)| *ipk).collect();
    ipks.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let grand_sks_vals: Vec<f64> = latest_by_student
        .values()
        .map(|(_, _, gs)| *gs)
        .filter(|&v| v > 0.0)
        .collect();

    let mut tier_cnts = [0i64; 5];
    for &g in &ipks {
        if g >= 3.5 {
            tier_cnts[0] += 1;
        } else if g >= 3.0 {
            tier_cnts[1] += 1;
        } else if g >= 2.5 {
            tier_cnts[2] += 1;
        } else if g >= 2.0 {
            tier_cnts[3] += 1;
        } else {
            tier_cnts[4] += 1;
        }
    }
    const TIER_KEYS: [&str; 5] = ["cumLaude", "veryGood", "good", "fair", "atRisk"];
    let tiers: Vec<GpaTierItem> = TIER_KEYS
        .into_iter()
        .zip(tier_cnts)
        .filter(|(_, v)| *v > 0)
        .map(|(k, value)| GpaTierItem {
            key: k.to_string(),
            value,
        })
        .collect();

    let years_sorted: Vec<String> = {
        let all: Vec<String> = ips_ipk_acc.keys().cloned().collect();
        if all.len() > 12 {
            all[all.len() - 12..].to_vec()
        } else {
            all
        }
    };
    let ips_vs_ipk_trend = (years_sorted.len() >= 2).then(|| ChartLineData {
        categories: years_sorted.clone(),
        series: vec![
            ChartLineSeries {
                name: "IPS".into(),
                values: years_sorted
                    .iter()
                    .map(|y| {
                        let r = ips_ipk_acc[y];
                        if r.1 > 0 { round2(r.0 / r.1 as f64) } else { 0.0 }
                    })
                    .collect(),
            },
            ChartLineSeries {
                name: "IPK".into(),
                values: years_sorted
                    .iter()
                    .map(|y| {
                        let r = ips_ipk_acc[y];
                        if r.3 > 0 { round2(r.2 / r.3 as f64) } else { 0.0 }
                    })
                    .collect(),
            },
        ],
    });

    const SKS_LABELS: [&str; 5] = ["< 12 SKS", "12–17 SKS", "18–20 SKS", "21–24 SKS", "> 24 SKS"];
    let n_ipk = ipks.len() as i64;
    let gpa_summary = GpaSummary {
        tiers,
        mean_ipk: (n_ipk > 0).then(|| round2(ipks.iter().sum::<f64>() / n_ipk as f64)),
        median_ipk: median_f64(&ipks).map(round2),
        min_ipk: ipks.first().copied().map(round2),
        max_ipk: ipks.last().copied().map(round2),
        cum_laude_pct: (n_ipk > 0).then(|| round1((tier_cnts[0] as f64 / n_ipk as f64) * 100.0)),
        at_risk_pct: (n_ipk > 0)
            .then(|| round1(((tier_cnts[3] + tier_cnts[4]) as f64 / n_ipk as f64) * 100.0)),
        recorded_students: n_ipk,
        mean_semester_sks: (!sem_sks_vals.is_empty())
            .then(|| round1(sem_sks_vals.iter().sum::<f64>() / sem_sks_vals.len() as f64)),
        mean_cumulative_sks: (!grand_sks_vals.is_empty())
            .then(|| round1(grand_sks_vals.iter().sum::<f64>() / grand_sks_vals.len() as f64)),
        sks_buckets: if !sem_sks_vals.is_empty() {
            SKS_LABELS
                .into_iter()
                .zip(sks_buckets_cnt)
                .map(|(name, v)| ChartSlice {
                    name: name.to_string(),
                    value: v as f64,
                })
                .collect()
        } else {
            Vec::new()
        },
        ips_vs_ipk_trend,
    };

    // Build LecturerHomebaseSummary (deduplicated per lecturer_id, newest homebase wins)
    let contract_names: HashMap<Uuid, String> = contract_rows.into_iter().collect();
    let lec_status_names: HashMap<Uuid, String> = lec_status_rows.into_iter().collect();
    let lec_defaults: HashMap<Uuid, (Option<Uuid>, Option<Uuid>)> = hb_lecs
        .into_iter()
        .map(|(lid, cid, sid)| (lid, (cid, sid)))
        .collect();

    let mut latest_hb: HashMap<Uuid, (Option<NaiveDateTime>, Uuid, Uuid)> = HashMap::new();
    for (lid, cid, sid, updated_at, created_at) in hb_rows {
        if lid.is_nil() {
            continue;
        }
        let ts = updated_at.or(created_at);
        latest_hb
            .entry(lid)
            .and_modify(|prev| {
                if ts > prev.0 {
                    *prev = (ts, cid, sid);
                }
            })
            .or_insert((ts, cid, sid));
    }
    let mut hb_contract_map: HashMap<String, i64> = HashMap::new();
    let mut hb_status_map: HashMap<String, i64> = HashMap::new();
    let homebase_count = latest_hb.len() as i64;
    for (lid, (_, cid, sid)) in latest_hb {
        let def = lec_defaults.get(&lid);
        let eff_cid = if !cid.is_nil() {
            Some(cid)
        } else {
            def.and_then(|(c, _)| *c).filter(|id| !id.is_nil())
        };
        let eff_sid = if !sid.is_nil() {
            Some(sid)
        } else {
            def.and_then(|(_, s)| *s).filter(|id| !id.is_nil())
        };
        let c_lbl = clean_label(eff_cid.and_then(|id| contract_names.get(&id)).map(String::as_str));
        let s_lbl = clean_label(eff_sid.and_then(|id| lec_status_names.get(&id)).map(String::as_str));
        *hb_contract_map.entry(c_lbl).or_insert(0) += 1;
        *hb_status_map.entry(s_lbl).or_insert(0) += 1;
    }

    // Build UnitDashboardResponse
    let unit_type = unit_type_model.map(|m| crate::dtos::common::reference::ReferenceResponse {
        id: m.id,
        code: m.code,
        alphabet_code: m.alphabet_code,
        name: m.name,
        created_at: m.created_at.unwrap_or_default(),
        updated_at: m.updated_at.unwrap_or_default(),
        deleted_at: m.deleted_at.map(|dt| dt.naive_utc()),
        sync_at: m.sync_at,
        created_by: m.created_by,
        updated_by: m.updated_by,
    });
    let institution = institution_model.map(|m| {
        crate::dtos::institution::master::institutions::InstitutionResponse {
            id: m.id,
            code: m.code,
            name: m.name,
            alphabet_code: m.alphabet_code,
            is_active: m.is_active,
            variety_id: m.variety_id,
            category_id: m.category_id,
            country_id: m.country_id,
            parent_id: m.parent_id,
            feeder_id: m.feeder_id,
            academic_year_id: m.academic_year_id,
            created_at: m.created_at,
            updated_at: m.updated_at,
            deleted_at: m.deleted_at,
            sync_at: m.sync_at,
            created_by: m.created_by,
            updated_by: m.updated_by,
        }
    });
    let education = education_model.map(|m| crate::dtos::literate::educations::EducationResponse {
        id: m.id,
        code: m.code,
        alphabet_code: m.alphabet_code,
        abbreviation: m.abbreviation,
        name: m.name,
        level_id: m.level_id,
        group_id: m.group_id,
        category_id: m.category_id,
        variety_id: m.variety_id,
        created_at: m.created_at,
        updated_at: m.updated_at,
        deleted_at: m.deleted_at,
        sync_at: m.sync_at,
        created_by: m.created_by,
        updated_by: m.updated_by,
    });
    let parent = parent_model.map(|m| {
        Box::new(UnitResponse {
            id: m.id,
            code: m.code,
            name: m.name,
            is_active: m.is_active,
            unit_type_id: m.unit_type_id,
            institution_id: m.institution_id,
            parent_id: m.parent_id,
            education_id: m.education_id,
            feeder_id: m.feeder_id,
            lft: m.lft,
            rght: m.rght,
            created_at: m.created_at,
            updated_at: m.updated_at,
            sync_at: m.sync_at,
            deleted_at: m.deleted_at,
            created_by: m.created_by,
            updated_by: m.updated_by,
            ..Default::default()
        })
    });

    let mut regency_source = vec![vec![serde_json::json!("total"), serde_json::json!("regency")]];
    for s in &trends.student_regions {
        regency_source.push(vec![
            serde_json::json!(s.value as i64),
            serde_json::json!(s.name),
        ]);
    }

    let course_cat_pie = UnitDashboardCourseCategoryDistribution {
        tooltip: ChartTooltip {
            trigger: "item".to_string(),
        },
        legend: PieLegend {
            top: "5%".to_string(),
            left: "center".to_string(),
        },
        series: vec![PieSeriesItem {
            name: "Course Type".to_string(),
            series_type: "pie".to_string(),
            radius: vec!["40%".to_string(), "70%".to_string()],
            avoid_label_overlap: false,
            item_style: PieItemStyle {
                border_radius: 10,
                border_color: "#fff".to_string(),
                border_width: 2,
            },
            label: PieLabel {
                show: false,
                position: Some("center".to_string()),
                font_size: None,
                font_weight: None,
            },
            emphasis: PieEmphasis {
                label: PieLabel {
                    show: true,
                    position: None,
                    font_size: Some(40),
                    font_weight: Some("bold".to_string()),
                },
            },
            label_line: PieLabelLine { show: false },
            data: trends
                .course_categories
                .iter()
                .map(|s| PieDataItem {
                    name: s.name.clone(),
                    value: s.value as i64,
                })
                .collect(),
        }],
    };

    let dashboard = UnitDashboardResponse {
        id: unit_item.id,
        code: unit_item.code,
        name: unit_item.name,
        is_active: unit_item.is_active,
        unit_type_id: unit_item.unit_type_id,
        institution_id: unit_item.institution_id,
        parent_id: unit_item.parent_id,
        education_id: unit_item.education_id,
        feeder_id: unit_item.feeder_id,
        lft: unit_item.lft,
        rght: unit_item.rght,
        created_at: unit_item.created_at,
        updated_at: unit_item.updated_at,
        sync_at: unit_item.sync_at,
        deleted_at: unit_item.deleted_at,
        created_by: unit_item.created_by,
        updated_by: unit_item.updated_by,
        unit_type,
        institution,
        education,
        parent,
        staffes,
        total_curriculum,
        matakuliah: UnitDashboardMatakuliah {
            total_matakuliah: total_courses,
            total_credit: round2(sum_credits),
        },
        student_academic_year_chart: build_line_chart_option(&trends.x_axis, trends.student_by_status),
        registered_student_academic_year_chart: build_line_chart_option(&trends.x_axis, trends.student_by_gender),
        course_category_distribution: course_cat_pie,
        student_regency_distribution: UnitDashboardStudentRegencyDistribution {
            tooltip: Some(ChartTooltip {
                trigger: "axis".to_string(),
            }),
            dataset: RegencyDataset {
                source: regency_source,
            },
            grid: RegencyGrid {
                contain_label: true,
            },
            x_axis: RegencyXAxis {
                name: "regency".to_string(),
            },
            y_axis: RegencyYAxis {
                axis_type: "category".to_string(),
            },
            series: vec![BarSeriesItem {
                series_type: "bar".to_string(),
                encode: BarEncode {
                    x: "amount".to_string(),
                    y: "product".to_string(),
                },
            }],
        },
        student_religion_distribution: build_line_chart_option(&trends.x_axis, trends.student_by_religion),
        average_gpa_trend: build_line_chart_option(
            &trends.x_axis,
            vec![("Average GPA (IPK)".to_string(), trends.avg_gpa_by_year)],
        ),
        lecturer_academic_group_distribution: build_pie_chart_option("Academic Group", &trends.lecturer_groups),
        lecturer_academic_rank_distribution: build_pie_chart_option("Academic Rank", &trends.lecturer_ranks),
    };

    let deep = UnitDeepChartData {
        total_students: demo.total_students,
        fetched_students: demo.fetched_students,
        feeder_synced_students: demo.feeder_synced_students,
        registered_students: demo.registered_students,
        nisn_students: demo.nisn_students,
        by_status,
        by_cohort,
        by_selection_type,
        by_registration_type,
        by_curriculum,
        demographic_sample: demo.demographic_sample,
        marital_status: demo.marital_status,
        marital_status_by_gender: demo.marital_status_by_gender,
        marital_status_by_cohort: demo.marital_status_by_cohort,
        religion: demo.religion,
        religion_by_gender: demo.religion_by_gender,
        gender: demo.gender,
        age: demo.age,
        age_classification: demo.age_classification,
        education: demo.education,
        occupation: demo.occupation,
        profession: demo.profession,
        income: demo.income,
        identification_type: demo.identification_type,
        residence_province: demo.residence_province,
        flags: demo.flags,
        completeness: demo.completeness,
        activity_status: slices_from_map(act_status_map),
        financing: slices_from_map(financing_map),
        gpa: gpa_summary,
        courses: courses_summary,
        operations,
        lecturers: LecturerHomebaseSummary {
            homebase_count,
            by_contract: slices_from_map(hb_contract_map),
            by_status: slices_from_map(hb_status_map),
        },
    };

    Ok(Json(UnitChartResponse { dashboard, deep }))
}
