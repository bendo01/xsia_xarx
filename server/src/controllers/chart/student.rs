use std::collections::{HashMap, HashSet};

use chrono::NaiveDateTime;
use salvo::prelude::*;
use sea_orm::{
    ColumnTrait, DatabaseConnection, EntityTrait, PaginatorTrait, QueryFilter, QuerySelect,
};
use uuid::Uuid;

use crate::controllers::chart::common::internal;
use crate::dtos::chart::{StudentChartResponse, StudentTotalsChart, StudentTrendPoint};
use crate::models::academic::campaign::transaction::{activities, grades};
use crate::models::academic::course::master::courses;
use crate::models::academic::general::reference::academic_years;
use crate::models::academic::student::adviser::counsellors;
use crate::models::academic::student::campaign::{detail_activities, student_activities};
use crate::models::academic::student::master::students;
use crate::services::auth::data_scope::{DataScope, is_own_student};

struct RawSemesterRow {
    id: Uuid,
    label: String,
    created_at: Option<NaiveDateTime>,
    act_total_credit: f64,
    act_grand_total_credit: f64,
    act_ips: f64,
    act_ipk: f64,
    detail_credits: f64,
    detail_graded_credits: f64,
    detail_weighted: f64,
}

/// Parses `(year, semester)` prefix such as `"2023 / 1"` or `"20231"`, mirroring `chronological`
/// in `web_app/src/lib/academic-trend.ts`.
fn parse_year_sem(label: &str) -> Option<(i32, i32)> {
    let bytes = label.as_bytes();
    let mut i = 0;
    while i + 4 <= bytes.len() {
        if bytes[i..i + 4].iter().all(|b| b.is_ascii_digit()) {
            let year = label[i..i + 4].parse::<i32>().ok()?;
            let mut j = i + 4;
            while j < bytes.len() && matches!(bytes[j], b' ' | b'\t' | b'/' | b'-') {
                j += 1;
            }
            let start = j;
            while j < bytes.len() && bytes[j].is_ascii_digit() {
                j += 1;
            }
            if j > start {
                let sem = label[start..j].parse::<i32>().ok()?;
                return Some((year, sem));
            }
        }
        i += 1;
    }
    None
}

fn build_student_trend(mut rows: Vec<RawSemesterRow>) -> Vec<StudentTrendPoint> {
    rows.sort_by(|a, b| {
        if let (Some((ya, sa)), Some((yb, sb))) = (parse_year_sem(&a.label), parse_year_sem(&b.label)) {
            if ya != yb {
                return ya.cmp(&yb);
            }
            if sa != sb {
                return sa.cmp(&sb);
            }
        }
        if a.created_at != b.created_at {
            return a.created_at.cmp(&b.created_at);
        }
        a.label.cmp(&b.label)
    });

    let mut run_credits = 0.0;
    let mut run_graded = 0.0;
    let mut run_weighted = 0.0;

    rows.into_iter()
        .map(|r| {
            let detail_ips = if r.detail_graded_credits > 0.0 {
                r.detail_weighted / r.detail_graded_credits
            } else {
                0.0
            };

            let sks = if r.detail_credits > 0.0 {
                r.detail_credits
            } else if r.act_total_credit > 0.0 {
                r.act_total_credit
            } else {
                0.0
            };
            let ips = if detail_ips > 0.0 {
                detail_ips
            } else if r.act_ips > 0.0 {
                r.act_ips
            } else {
                0.0
            };
            let graded = if r.detail_graded_credits > 0.0 {
                r.detail_graded_credits
            } else {
                sks
            };
            let weighted = if r.detail_weighted > 0.0 {
                r.detail_weighted
            } else {
                ips * graded
            };

            run_credits += sks;
            run_graded += graded;
            run_weighted += weighted;
            let running_ipk = if run_graded > 0.0 {
                run_weighted / run_graded
            } else {
                ips
            };

            let total_sks = if run_credits > 0.0 {
                run_credits
            } else if r.act_grand_total_credit > 0.0
                && (r.act_grand_total_credit - r.act_total_credit).abs() > f64::EPSILON
            {
                r.act_grand_total_credit
            } else {
                sks
            };
            let ipk = if running_ipk > 0.0 {
                running_ipk
            } else if r.act_ipk > 0.0 && (r.act_ipk - r.act_ips).abs() > 0.001 {
                r.act_ipk
            } else {
                ips
            };

            StudentTrendPoint {
                id: r.id,
                label: r.label,
                ips,
                ipk,
                sks,
                total_sks,
            }
        })
        .collect()
}

/// Optimized student chart endpoint using pure SeaORM projected queries in parallel
/// (replaces 1 + 10 sequential `detail-activities` HTTP calls).
#[endpoint(tags("Charts"), status_codes(200, 400, 404, 500), parameters(("student_id" = uuid::Uuid, Path)))]
pub async fn overview(
    req: &mut Request,
    depot: &mut Depot,
) -> Result<Json<StudentChartResponse>, StatusError> {
    let db = depot
        .get_typed::<DatabaseConnection>()
        .map_err(|_| StatusError::internal_server_error().brief("Database connection missing"))?;

    let id_str = req
        .param::<String>("student_id")
        .or_else(|| req.param::<String>("id"))
        .ok_or_else(|| StatusError::bad_request().brief("Missing parameter student_id"))?;
    let student_id = Uuid::parse_str(&id_str)
        .map_err(|_| StatusError::bad_request().brief("Invalid UUID format"))?;

    let scope = DataScope::resolve(db, depot).await?;
    let visible = scope.is_visible::<students::Entity, _>(db, student_id).await?
        || is_own_student(db, depot, student_id).await?;
    if !visible {
        return Err(StatusError::not_found().brief("Student not found"));
    }

    let student = students::Entity::find_by_id(student_id)
        .filter(students::Column::DeletedAt.is_null())
        .one(db)
        .await
        .map_err(internal)?
        .ok_or_else(|| StatusError::not_found().brief("Student not found"))?;

    // Wave 1: student_activities projection + adviser count in parallel
    let acts_fut = student_activities::Entity::find()
        .filter(student_activities::Column::DeletedAt.is_null())
        .filter(student_activities::Column::StudentId.eq(student_id))
        .select_only()
        .column(student_activities::Column::Id)
        .column(student_activities::Column::Name)
        .column(student_activities::Column::UnitActivityId)
        .column(student_activities::Column::CreatedAt)
        .column(student_activities::Column::TotalCredit)
        .column(student_activities::Column::GrandTotalCredit)
        .column(student_activities::Column::CumulativeIndex)
        .column(student_activities::Column::GrandCumulativeIndex)
        .into_tuple::<(
            Uuid,
            Option<String>,
            Uuid,
            Option<NaiveDateTime>,
            Option<f64>,
            Option<f64>,
            f64,
            f64,
        )>()
        .all(db);

    let adviser_fut = counsellors::Entity::find()
        .filter(counsellors::Column::DeletedAt.is_null())
        .filter(counsellors::Column::StudentId.eq(student_id))
        .count(db);

    let (act_rows, adviser_count_u64) = tokio::try_join!(acts_fut, adviser_fut).map_err(internal)?;
    let adviser_count = adviser_count_u64 as i64;

    if act_rows.is_empty() {
        return Ok(Json(StudentChartResponse {
            student_id: student.id,
            code: student.code,
            name: student.name,
            totals: StudentTotalsChart {
                latest_ipk: 0.0,
                latest_ips: 0.0,
                cumulative_sks: 0.0,
                latest_semester_sks: 0.0,
                semester_count: 0,
                adviser_count,
                best_semester_ips: None,
                best_semester_label: None,
            },
            trend: Vec::new(),
        }));
    }

    // Wave 2: all detail_activities for this student + unit activities in parallel
    let act_ids: Vec<Uuid> = act_rows.iter().map(|r| r.0).collect();
    let ua_ids: Vec<Uuid> = act_rows
        .iter()
        .map(|r| r.2)
        .filter(|id| !id.is_nil())
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();

    let details_fut = detail_activities::Entity::find()
        .filter(detail_activities::Column::DeletedAt.is_null())
        .filter(detail_activities::Column::ActivityId.is_in(act_ids))
        .select_only()
        .column(detail_activities::Column::ActivityId)
        .column(detail_activities::Column::Credit)
        .column(detail_activities::Column::CourseId)
        .column(detail_activities::Column::GradeId)
        .into_tuple::<(Uuid, Option<f64>, Uuid, Option<Uuid>)>()
        .all(db);

    let ua_fut = async {
        if ua_ids.is_empty() {
            return Ok(Vec::new());
        }
        activities::Entity::find()
            .filter(activities::Column::DeletedAt.is_null())
            .filter(activities::Column::Id.is_in(ua_ids))
            .select_only()
            .column(activities::Column::Id)
            .column(activities::Column::AcademicYearId)
            .into_tuple::<(Uuid, Uuid)>()
            .all(db)
            .await
    };

    let (detail_rows, ua_rows) = tokio::try_join!(details_fut, ua_fut).map_err(internal)?;
    let ua_to_ay: HashMap<Uuid, Uuid> = ua_rows.into_iter().collect();

    // Wave 3: courses, grades, academic_years in parallel
    let course_ids: Vec<Uuid> = detail_rows
        .iter()
        .map(|(_, _, cid, _)| *cid)
        .filter(|id| !id.is_nil())
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();
    let grade_ids: Vec<Uuid> = detail_rows
        .iter()
        .filter_map(|(_, _, _, gid)| *gid)
        .filter(|id| !id.is_nil())
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();
    let ay_ids: Vec<Uuid> = ua_to_ay
        .values()
        .copied()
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
            .column(courses::Column::TotalCredit)
            .into_tuple::<(Uuid, f64)>()
            .all(db)
            .await
    };
    let grades_fut = async {
        if grade_ids.is_empty() {
            return Ok(Vec::new());
        }
        grades::Entity::find()
            .filter(grades::Column::DeletedAt.is_null())
            .filter(grades::Column::Id.is_in(grade_ids))
            .select_only()
            .column(grades::Column::Id)
            .column(grades::Column::Grade)
            .into_tuple::<(Uuid, f64)>()
            .all(db)
            .await
    };
    let ays_fut = async {
        if ay_ids.is_empty() {
            return Ok(Vec::new());
        }
        academic_years::Entity::find()
            .filter(academic_years::Column::DeletedAt.is_null())
            .filter(academic_years::Column::Id.is_in(ay_ids))
            .select_only()
            .column(academic_years::Column::Id)
            .column(academic_years::Column::Name)
            .into_tuple::<(Uuid, String)>()
            .all(db)
            .await
    };

    let (course_rows, grade_rows, ay_rows) =
        tokio::try_join!(courses_fut, grades_fut, ays_fut).map_err(internal)?;

    let course_credits: HashMap<Uuid, f64> = course_rows.into_iter().collect();
    let grade_points: HashMap<Uuid, f64> = grade_rows.into_iter().collect();
    let ay_names: HashMap<Uuid, String> = ay_rows.into_iter().collect();

    // Aggregate detail stats per student_activity
    let mut detail_acc: HashMap<Uuid, (f64, f64, f64)> = HashMap::new();
    for (act_id, da_credit, course_id, grade_id) in detail_rows {
        let credit = da_credit
            .filter(|&c| c > 0.0)
            .or_else(|| course_credits.get(&course_id).copied())
            .unwrap_or(0.0);
        let entry = detail_acc.entry(act_id).or_insert((0.0, 0.0, 0.0));
        entry.0 += credit;
        if let Some(gid) = grade_id
            && !gid.is_nil()
            && let Some(&gp) = grade_points.get(&gid)
        {
            entry.1 += credit;
            entry.2 += gp * credit;
        }
    }

    let raw_rows: Vec<RawSemesterRow> = act_rows
        .into_iter()
        .map(
            |(id, sa_name, ua_id, created_at, total_credit, grand_total_credit, ips, ipk)| {
                let label = ua_to_ay
                    .get(&ua_id)
                    .and_then(|ay_id| ay_names.get(ay_id))
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty())
                    .or_else(|| sa_name.map(|s| s.trim().to_string()).filter(|s| !s.is_empty()))
                    .unwrap_or_default();
                let (detail_credits, detail_graded_credits, detail_weighted) =
                    detail_acc.get(&id).copied().unwrap_or((0.0, 0.0, 0.0));
                RawSemesterRow {
                    id,
                    label,
                    created_at,
                    act_total_credit: total_credit.unwrap_or(0.0),
                    act_grand_total_credit: grand_total_credit.unwrap_or(0.0),
                    act_ips: ips,
                    act_ipk: ipk,
                    detail_credits,
                    detail_graded_credits,
                    detail_weighted,
                }
            },
        )
        .collect();

    let trend = build_student_trend(raw_rows);

    let latest = trend.last();
    let best = trend
        .iter()
        .filter(|p| p.ips > 0.0)
        .max_by(|a, b| a.ips.partial_cmp(&b.ips).unwrap_or(std::cmp::Ordering::Equal));

    let totals = StudentTotalsChart {
        latest_ipk: latest.map_or(0.0, |p| p.ipk),
        latest_ips: latest.map_or(0.0, |p| p.ips),
        cumulative_sks: latest.map_or(0.0, |p| p.total_sks),
        latest_semester_sks: latest.map_or(0.0, |p| p.sks),
        semester_count: trend.len() as i64,
        adviser_count,
        best_semester_ips: best.map(|p| p.ips),
        best_semester_label: best.and_then(|p| (!p.label.is_empty()).then(|| p.label.clone())),
    };

    Ok(Json(StudentChartResponse {
        student_id: student.id,
        code: student.code,
        name: student.name,
        totals,
        trend,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_credit_weighted_trend_in_chronological_order() {
        let id1 = Uuid::new_v4();
        let id2 = Uuid::new_v4();
        let trend = build_student_trend(vec![
            RawSemesterRow {
                id: id2,
                label: "2023 / 2".into(),
                created_at: None,
                act_total_credit: 20.0,
                act_grand_total_credit: 40.0,
                act_ips: 3.0,
                act_ipk: 3.0,
                detail_credits: 20.0,
                detail_graded_credits: 20.0,
                detail_weighted: 80.0,
            },
            RawSemesterRow {
                id: id1,
                label: "2023 / 1".into(),
                created_at: None,
                act_total_credit: 20.0,
                act_grand_total_credit: 20.0,
                act_ips: 3.0,
                act_ipk: 3.0,
                detail_credits: 20.0,
                detail_graded_credits: 20.0,
                detail_weighted: 60.0,
            },
        ]);
        assert_eq!(trend.len(), 2);
        assert_eq!(trend[0].id, id1);
        assert_eq!(trend[0].ips, 3.0);
        assert_eq!(trend[0].ipk, 3.0);
        assert_eq!(trend[0].total_sks, 20.0);
        assert_eq!(trend[1].id, id2);
        assert_eq!(trend[1].ips, 4.0);
        assert_eq!(trend[1].ipk, 3.5);
        assert_eq!(trend[1].total_sks, 40.0);
    }
}
