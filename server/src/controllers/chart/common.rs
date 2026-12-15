use std::collections::{BTreeMap, HashMap, HashSet};

use chrono::{Datelike, NaiveDate, NaiveDateTime, Utc};
use salvo::prelude::*;
use sea_orm::sea_query::{Expr, Func};
use sea_orm::{
    ColumnTrait, Condition, DatabaseConnection, EntityTrait, FromQueryResult, JoinType,
    QueryFilter, QueryOrder, QuerySelect, RelationTrait,
};
use uuid::Uuid;

use crate::dtos::chart::{
    AgeSummary, ChartLineData, ChartLineSeries, ChartSlice, CompletenessItem, CompletenessSummary,
    DemographicFlags, DemographicSampleInfo, IndividualDemographicsChart,
};
use crate::models::academic::campaign::transaction::activities as campaign_activities;
use crate::models::academic::course::master::courses;
use crate::models::academic::course::reference::{groups as course_groups, varieties as course_varieties};
use crate::models::academic::general::reference::academic_years;
use crate::models::academic::lecturer::master::lecturers;
use crate::models::academic::lecturer::reference::{groups as lecturer_groups_ref, ranks as lecturer_ranks_ref};
use crate::models::academic::lecturer::transaction::{academic_groups, academic_ranks, homebases};
use crate::models::academic::student::campaign::student_activities;
use crate::models::academic::student::master::students;
use crate::models::academic::student::reference::statuses as student_statuses;
use crate::models::contact::master::residences;
use crate::models::institution::master::{employees, staffes};
use crate::models::literate::educations;
use crate::models::location::{provinces, regencies};
use crate::models::person::master::individual;
use crate::models::person::reference::{
    age_classification, gender, identification_type, income, marital_status, occupation,
    profession, religion,
};

pub const UNKNOWN_KEY: &str = "__unknown__";
pub const INDIVIDUAL_MORPHABLE_TYPE: &str = "App\\Models\\Person\\Master\\Individual";
pub const STUDY_PROGRAM_TYPE_CODE: i32 = 5;

pub fn internal(e: impl std::fmt::Display) -> StatusError {
    StatusError::internal_server_error().brief(e.to_string())
}

pub fn round1(n: f64) -> f64 {
    (n * 10.0).round() / 10.0
}

pub fn round2(n: f64) -> f64 {
    (n * 100.0).round() / 100.0
}

pub fn is_non_nil(id: Option<Uuid>) -> bool {
    id.is_some_and(|u| !u.is_nil())
}

pub fn is_unknown_label(v: &str) -> bool {
    matches!(
        v.trim().to_lowercase().as_str(),
        "" | "-" | "tidak diketahui" | "unknown" | "n/a" | "null" | "none" | "belum diisi" | "__unknown__"
    )
}

pub fn clean_label(v: Option<&str>) -> String {
    match v {
        Some(s) => {
            let trimmed = s.trim();
            if trimmed.is_empty() || is_unknown_label(trimmed) {
                UNKNOWN_KEY.to_string()
            } else {
                trimmed.to_string()
            }
        }
        None => UNKNOWN_KEY.to_string(),
    }
}

/// Computes integer age in years from `birth_date` as of `today`, bounded to `10..=100`.
pub fn compute_age_years(birth_date: NaiveDate, today: NaiveDate) -> Option<i64> {
    let mut age = today.year() - birth_date.year();
    if (today.month(), today.day()) < (birth_date.month(), birth_date.day()) {
        age -= 1;
    }
    (10..=100).contains(&age).then_some(age as i64)
}

/// Computes unrestricted integer age in years for living individuals (administrator age groups).
pub fn compute_raw_age_years(birth_date: NaiveDate, today: NaiveDate) -> i32 {
    let mut age = today.year() - birth_date.year();
    if (today.month(), today.day()) < (birth_date.month(), birth_date.day()) {
        age -= 1;
    }
    age
}

pub fn median_f64(sorted_asc: &[f64]) -> Option<f64> {
    if sorted_asc.is_empty() {
        return None;
    }
    let mid = sorted_asc.len() / 2;
    if sorted_asc.len() % 2 == 1 {
        Some(sorted_asc[mid])
    } else {
        Some((sorted_asc[mid - 1] + sorted_asc[mid]) / 2.0)
    }
}

/// Mirrors `statusTone(name) === 'green'` in `web_app/src/lib/status-tone.ts`.
pub fn is_active_student_status(name: &str) -> bool {
    let n = name.trim().to_lowercase();
    if n.is_empty() || n == "-" {
        return false;
    }
    if n.contains("non-aktif")
        || n.contains("non aktif")
        || n.contains("nonaktif")
        || n.contains("tidak aktif")
        || n.contains("inactive")
        || n.contains("tidak diketahui")
        || n.contains("unknown")
    {
        return false;
    }
    n.contains("aktif") || n.contains("active")
}

/// Mirrors `isInactiveLecturerStatus(name)` in `web_app/src/server/institution.ts`.
pub fn is_inactive_lecturer_status(name: &str) -> bool {
    let n = name.trim().to_lowercase();
    if n.is_empty() {
        return false;
    }
    n.contains("non-aktif")
        || n.contains("non aktif")
        || n.contains("nonaktif")
        || n.contains("tidak aktif")
        || n.contains("inactive")
        || n.contains("keluar")
        || n.contains("pensiun")
        || n.contains("meninggal")
        || n.contains("wafat")
        || n.contains("berhenti")
        || n.contains("diberhentikan")
        || n.contains("resign")
        || n.contains("putus")
}

/// Mirrors `isStudyProgramType` in `web_app/src/server/institution.ts`.
pub fn is_study_program_type(code: Option<i32>, name: Option<&str>) -> bool {
    if let Some(c) = code {
        return c == STUDY_PROGRAM_TYPE_CODE;
    }
    let Some(raw) = name else {
        return false;
    };
    let s = raw.trim().to_lowercase();
    if s.is_empty() || s.contains("fakultas") || s.contains("pengelola") {
        return false;
    }
    s.starts_with("program studi") || s.starts_with("prodi") || s.starts_with("study program")
}

pub fn sort_slices(mut items: Vec<ChartSlice>) -> Vec<ChartSlice> {
    items.sort_by(|a, b| {
        let a_unk = a.name == UNKNOWN_KEY;
        let b_unk = b.name == UNKNOWN_KEY;
        match (a_unk, b_unk) {
            (true, false) => std::cmp::Ordering::Greater,
            (false, true) => std::cmp::Ordering::Less,
            _ => b
                .value
                .partial_cmp(&a.value)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| a.name.cmp(&b.name)),
        }
    });
    items
}

pub fn slices_from_map(map: HashMap<String, i64>) -> Vec<ChartSlice> {
    sort_slices(
        map.into_iter()
            .filter(|(_, v)| *v > 0)
            .map(|(name, v)| ChartSlice {
                name,
                value: v as f64,
            })
            .collect(),
    )
}

pub fn trim_trailing_empty(line: Option<ChartLineData>) -> Option<ChartLineData> {
    let line = line?;
    if line.categories.is_empty() || line.series.is_empty() {
        return None;
    }
    let mut last_non_empty: Option<usize> = None;
    for i in 0..line.categories.len() {
        if line
            .series
            .iter()
            .any(|s| s.values.get(i).copied().unwrap_or(0.0) > 0.0)
        {
            last_non_empty = Some(i);
        }
    }
    let end = last_non_empty? + 1;
    let categories = line.categories[..end].to_vec();
    let series: Vec<ChartLineSeries> = line
        .series
        .into_iter()
        .map(|s| ChartLineSeries {
            name: s.name,
            values: s.values[..end.min(s.values.len())].to_vec(),
        })
        .filter(|s| s.values.iter().any(|&v| v > 0.0))
        .collect();

    if categories.is_empty() || series.is_empty() {
        None
    } else {
        Some(ChartLineData { categories, series })
    }
}

pub fn build_cross_tab(
    rows: &[(String, String, i64)],
    sort_alpha: bool,
    max_categories: usize,
) -> Option<ChartLineData> {
    if rows.is_empty() {
        return None;
    }

    let mut cat_totals: HashMap<String, i64> = HashMap::new();
    let mut series_totals: HashMap<String, i64> = HashMap::new();
    let mut matrix: HashMap<(String, String), i64> = HashMap::new();

    for (cat, ser, cnt) in rows {
        if *cnt <= 0 {
            continue;
        }
        *cat_totals.entry(cat.clone()).or_insert(0) += *cnt;
        *series_totals.entry(ser.clone()).or_insert(0) += *cnt;
        *matrix.entry((cat.clone(), ser.clone())).or_insert(0) += *cnt;
    }

    let mut categories: Vec<String> = cat_totals.keys().cloned().collect();
    if sort_alpha {
        categories.sort_by(|a, b| match (a == UNKNOWN_KEY, b == UNKNOWN_KEY) {
            (true, false) => std::cmp::Ordering::Greater,
            (false, true) => std::cmp::Ordering::Less,
            _ => a.cmp(b),
        });
        if categories.len() > max_categories {
            categories = categories[categories.len() - max_categories..].to_vec();
        }
    } else {
        categories.sort_by(|a, b| match (a == UNKNOWN_KEY, b == UNKNOWN_KEY) {
            (true, false) => std::cmp::Ordering::Greater,
            (false, true) => std::cmp::Ordering::Less,
            _ => cat_totals
                .get(b)
                .unwrap_or(&0)
                .cmp(cat_totals.get(a).unwrap_or(&0))
                .then_with(|| a.cmp(b)),
        });
        categories.truncate(max_categories);
    }

    let mut series_names: Vec<String> = series_totals.keys().cloned().collect();
    series_names.sort_by(|a, b| match (a == UNKNOWN_KEY, b == UNKNOWN_KEY) {
        (true, false) => std::cmp::Ordering::Greater,
        (false, true) => std::cmp::Ordering::Less,
        _ => series_totals
            .get(b)
            .unwrap_or(&0)
            .cmp(series_totals.get(a).unwrap_or(&0))
            .then_with(|| a.cmp(b)),
    });

    if categories.is_empty() || series_names.is_empty() {
        return None;
    }

    let series = series_names
        .into_iter()
        .map(|ser| {
            let values = categories
                .iter()
                .map(|cat| *matrix.get(&(cat.clone(), ser.clone())).unwrap_or(&0) as f64)
                .collect();
            ChartLineSeries { name: ser, values }
        })
        .collect();

    Some(ChartLineData { categories, series })
}

pub fn line_from_tuples(x_axis: &[String], series: &[(String, Vec<f64>)]) -> Option<ChartLineData> {
    if x_axis.is_empty() || series.is_empty() {
        return None;
    }
    trim_trailing_empty(Some(ChartLineData {
        categories: x_axis.to_vec(),
        series: series
            .iter()
            .map(|(name, values)| ChartLineSeries {
                name: name.clone(),
                values: values.clone(),
            })
            .collect(),
    }))
}

pub fn empty_demographics() -> IndividualDemographicsChart {
    IndividualDemographicsChart {
        total_students: 0,
        fetched_students: 0,
        feeder_synced_students: 0,
        registered_students: 0,
        nisn_students: 0,
        demographic_sample: DemographicSampleInfo {
            sampled: 0,
            total: 0,
            is_sampled: false,
        },
        marital_status: Vec::new(),
        marital_status_by_gender: None,
        marital_status_by_cohort: None,
        religion: Vec::new(),
        religion_by_gender: None,
        gender: Vec::new(),
        age: AgeSummary {
            buckets: Vec::new(),
            average: None,
            median: None,
            min: None,
            max: None,
            known_count: 0,
        },
        age_classification: Vec::new(),
        education: Vec::new(),
        occupation: Vec::new(),
        profession: Vec::new(),
        income: Vec::new(),
        identification_type: Vec::new(),
        residence_province: Vec::new(),
        flags: DemographicFlags {
            special_need: 0,
            kip_kps: 0,
            deceased: 0,
        },
        completeness: CompletenessSummary {
            items: Vec::new(),
            overall_pct: 0.0,
        },
    }
}

/// Loads `(id -> name)` maps for all 9 person reference tables in parallel using SeaORM projections.
pub struct PersonReferenceMaps {
    pub genders: HashMap<Uuid, String>,
    pub religions: HashMap<Uuid, String>,
    pub marital_statuses: HashMap<Uuid, String>,
    pub age_classifications: HashMap<Uuid, String>,
    pub educations: HashMap<Uuid, String>,
    pub occupations: HashMap<Uuid, String>,
    pub professions: HashMap<Uuid, String>,
    pub incomes: HashMap<Uuid, String>,
    pub identification_types: HashMap<Uuid, String>,
}

pub async fn load_person_reference_maps(
    db: &DatabaseConnection,
) -> Result<PersonReferenceMaps, StatusError> {
    let f_genders = gender::Entity::find()
        .filter(gender::Column::DeletedAt.is_null())
        .select_only()
        .column(gender::Column::Id)
        .column(gender::Column::Name)
        .into_tuple::<(Uuid, String)>()
        .all(db);
    let f_religions = religion::Entity::find()
        .filter(religion::Column::DeletedAt.is_null())
        .select_only()
        .column(religion::Column::Id)
        .column(religion::Column::Name)
        .into_tuple::<(Uuid, String)>()
        .all(db);
    let f_marital = marital_status::Entity::find()
        .filter(marital_status::Column::DeletedAt.is_null())
        .select_only()
        .column(marital_status::Column::Id)
        .column(marital_status::Column::Name)
        .into_tuple::<(Uuid, String)>()
        .all(db);
    let f_age_cls = age_classification::Entity::find()
        .filter(age_classification::Column::DeletedAt.is_null())
        .select_only()
        .column(age_classification::Column::Id)
        .column(age_classification::Column::Name)
        .into_tuple::<(Uuid, String)>()
        .all(db);
    let f_edu = educations::Entity::find()
        .filter(educations::Column::DeletedAt.is_null())
        .select_only()
        .column(educations::Column::Id)
        .column(educations::Column::Name)
        .into_tuple::<(Uuid, String)>()
        .all(db);
    let f_occ = occupation::Entity::find()
        .filter(occupation::Column::DeletedAt.is_null())
        .select_only()
        .column(occupation::Column::Id)
        .column(occupation::Column::Name)
        .into_tuple::<(Uuid, String)>()
        .all(db);
    let f_prof = profession::Entity::find()
        .filter(profession::Column::DeletedAt.is_null())
        .select_only()
        .column(profession::Column::Id)
        .column(profession::Column::Name)
        .into_tuple::<(Uuid, String)>()
        .all(db);
    let f_inc = income::Entity::find()
        .filter(income::Column::DeletedAt.is_null())
        .select_only()
        .column(income::Column::Id)
        .column(income::Column::Name)
        .into_tuple::<(Uuid, String)>()
        .all(db);
    let f_id_type = identification_type::Entity::find()
        .filter(identification_type::Column::DeletedAt.is_null())
        .select_only()
        .column(identification_type::Column::Id)
        .column(identification_type::Column::Name)
        .into_tuple::<(Uuid, String)>()
        .all(db);

    let (g, r, ms, ac, ed, oc, pr, inc, idt) = tokio::try_join!(
        f_genders,
        f_religions,
        f_marital,
        f_age_cls,
        f_edu,
        f_occ,
        f_prof,
        f_inc,
        f_id_type
    )
    .map_err(internal)?;

    Ok(PersonReferenceMaps {
        genders: g.into_iter().collect(),
        religions: r.into_iter().collect(),
        marital_statuses: ms.into_iter().collect(),
        age_classifications: ac.into_iter().collect(),
        educations: ed.into_iter().collect(),
        occupations: oc.into_iter().collect(),
        professions: pr.into_iter().collect(),
        incomes: inc.into_iter().collect(),
        identification_types: idt.into_iter().collect(),
    })
}

#[derive(FromQueryResult)]
struct IndividualDemoRow {
    id: Uuid,
    birth_date: NaiveDate,
    gender_id: Uuid,
    religion_id: Uuid,
    marital_status_id: Uuid,
    age_classification_id: Option<Uuid>,
    education_id: Option<Uuid>,
    occupation_id: Option<Uuid>,
    profession_id: Uuid,
    income_id: Option<Uuid>,
    identification_type_id: Uuid,
    is_special_need: bool,
    is_social_protection_card_recipient: bool,
    is_deceased: Option<bool>,
}

/// Full-census student demographics across `unit_ids` using projected SeaORM queries run in parallel
/// (replaces 120–160+ sequential individual HTTP lookups without any raw SQL).
pub async fn fetch_student_demographics(
    db: &DatabaseConnection,
    unit_ids: &[Uuid],
) -> Result<IndividualDemographicsChart, StatusError> {
    if unit_ids.is_empty() {
        return Ok(empty_demographics());
    }

    // Step 1: Minimal student projection + reference maps + academic years + provinces in parallel
    let students_fut = students::Entity::find()
        .filter(students::Column::DeletedAt.is_null())
        .filter(students::Column::UnitId.is_in(unit_ids.iter().copied()))
        .select_only()
        .column(students::Column::IndividualId)
        .column(students::Column::AcademicYearId)
        .column(students::Column::Nisn)
        .column(students::Column::IdMahasiswa)
        .column(students::Column::IdRegistrasiMahasiswa)
        .column(students::Column::CreatedAt)
        .into_tuple::<(
            Uuid,
            Uuid,
            Option<String>,
            Option<Uuid>,
            Option<Uuid>,
            Option<NaiveDateTime>,
        )>()
        .all(db);

    let ay_fut = academic_years::Entity::find()
        .filter(academic_years::Column::DeletedAt.is_null())
        .select_only()
        .column(academic_years::Column::Id)
        .column(academic_years::Column::Name)
        .column(academic_years::Column::FeederName)
        .into_tuple::<(Uuid, String, String)>()
        .all(db);

    let prov_fut = provinces::Entity::find()
        .filter(provinces::Column::DeletedAt.is_null())
        .select_only()
        .column(provinces::Column::Id)
        .column(provinces::Column::Name)
        .into_tuple::<(Uuid, Option<String>)>()
        .all(db);

    let (student_rows, refs, ay_rows, prov_rows) = tokio::try_join!(
        async { students_fut.await.map_err(internal) },
        load_person_reference_maps(db),
        async { ay_fut.await.map_err(internal) },
        async { prov_fut.await.map_err(internal) },
    )?;

    let total_students = student_rows.len() as i64;
    if total_students == 0 {
        return Ok(empty_demographics());
    }

    let ay_name_map: HashMap<Uuid, String> = ay_rows
        .into_iter()
        .map(|(id, name, feeder)| {
            let label = if !name.trim().is_empty() {
                name
            } else {
                feeder
            };
            (id, label)
        })
        .collect();

    let prov_name_map: HashMap<Uuid, String> = prov_rows
        .into_iter()
        .filter_map(|(id, name)| name.map(|n| (id, n)))
        .collect();

    let mut feeder_synced_students = 0i64;
    let registered_students = total_students; // `students.registered` is NOT NULL
    let mut nisn_students = 0i64;
    let mut ind_latest_cohort: HashMap<Uuid, (Option<NaiveDateTime>, Uuid)> = HashMap::new();

    for (ind_id, ay_id, nisn, id_mhs, id_reg, created_at) in student_rows {
        if is_non_nil(id_mhs) || is_non_nil(id_reg) {
            feeder_synced_students += 1;
        }
        if nisn.as_deref().is_some_and(|n| !n.trim().is_empty()) {
            nisn_students += 1;
        }
        if !ind_id.is_nil() {
            ind_latest_cohort
                .entry(ind_id)
                .and_modify(|(prev_ts, prev_ay)| {
                    if created_at > *prev_ts {
                        *prev_ts = created_at;
                        *prev_ay = ay_id;
                    }
                })
                .or_insert((created_at, ay_id));
        }
    }

    let unique_ind_ids: Vec<Uuid> = ind_latest_cohort.keys().copied().collect();
    if unique_ind_ids.is_empty() {
        let mut empty = empty_demographics();
        empty.total_students = total_students;
        empty.fetched_students = total_students;
        empty.feeder_synced_students = feeder_synced_students;
        empty.registered_students = registered_students;
        empty.nisn_students = nisn_students;
        empty.demographic_sample.total = total_students;
        return Ok(empty);
    }

    // Step 2: Projected individuals + first residence province in parallel via SeaORM
    let inds_fut = individual::Entity::find()
        .filter(individual::Column::DeletedAt.is_null())
        .filter(individual::Column::Id.is_in(unique_ind_ids.iter().copied()))
        .select_only()
        .column(individual::Column::Id)
        .column(individual::Column::BirthDate)
        .column(individual::Column::GenderId)
        .column(individual::Column::ReligionId)
        .column(individual::Column::MaritalStatusId)
        .column(individual::Column::AgeClassificationId)
        .column(individual::Column::EducationId)
        .column(individual::Column::OccupationId)
        .column(individual::Column::ProfessionId)
        .column(individual::Column::IncomeId)
        .column(individual::Column::IdentificationTypeId)
        .column(individual::Column::IsSpecialNeed)
        .column(individual::Column::IsSocialProtectionCardRecipient)
        .column(individual::Column::IsDeceased)
        .into_model::<IndividualDemoRow>()
        .all(db);

    let res_fut = residences::Entity::find()
        .filter(residences::Column::DeletedAt.is_null())
        .filter(residences::Column::ResidenceableId.is_in(unique_ind_ids.iter().copied()))
        .filter(
            Condition::any()
                .add(residences::Column::ResidenceableType.eq(INDIVIDUAL_MORPHABLE_TYPE))
                .add(residences::Column::ResidenceableType.is_null()),
        )
        .order_by_asc(residences::Column::CreatedAt)
        .select_only()
        .column(residences::Column::ResidenceableId)
        .column(residences::Column::ProvinceId)
        .into_tuple::<(Option<Uuid>, Option<Uuid>)>()
        .all(db);

    let (ind_rows, res_rows) = tokio::try_join!(inds_fut, res_fut).map_err(internal)?;

    let mut first_province_by_ind: HashMap<Uuid, Uuid> = HashMap::new();
    for (res_ind, prov_id) in res_rows {
        if let (Some(iid), Some(pid)) = (res_ind, prov_id)
            && !pid.is_nil()
        {
            first_province_by_ind.entry(iid).or_insert(pid);
        }
    }

    let today = Utc::now().date_naive();
    let sampled = ind_rows.len() as i64;

    let mut gender_counts: HashMap<String, i64> = HashMap::new();
    let mut religion_counts: HashMap<String, i64> = HashMap::new();
    let mut marital_counts: HashMap<String, i64> = HashMap::new();
    let mut age_class_counts: HashMap<String, i64> = HashMap::new();
    let mut education_counts: HashMap<String, i64> = HashMap::new();
    let mut occupation_counts: HashMap<String, i64> = HashMap::new();
    let mut profession_counts: HashMap<String, i64> = HashMap::new();
    let mut income_counts: HashMap<String, i64> = HashMap::new();
    let mut id_type_counts: HashMap<String, i64> = HashMap::new();
    let mut province_counts: HashMap<String, i64> = HashMap::new();

    let mut mg_counts: HashMap<(String, String), i64> = HashMap::new();
    let mut mc_counts: HashMap<(String, String), i64> = HashMap::new();
    let mut rg_counts: HashMap<(String, String), i64> = HashMap::new();

    let mut ages: Vec<i64> = Vec::with_capacity(ind_rows.len());
    let mut age_buckets = [0i64; 6];
    let mut special_need = 0i64;
    let mut kip_kps = 0i64;
    let mut deceased = 0i64;

    for IndividualDemoRow {
        id: iid,
        birth_date,
        gender_id: g_id,
        religion_id: r_id,
        marital_status_id: ms_id,
        age_classification_id: ac_id,
        education_id: ed_id,
        occupation_id: occ_id,
        profession_id: prof_id,
        income_id: inc_id,
        identification_type_id: idt_id,
        is_special_need: is_sn,
        is_social_protection_card_recipient: is_kip,
        is_deceased: is_dec,
    } in ind_rows
    {
        let g = clean_label(refs.genders.get(&g_id).map(String::as_str));
        let r = clean_label(refs.religions.get(&r_id).map(String::as_str));
        let ms = clean_label(refs.marital_statuses.get(&ms_id).map(String::as_str));
        let ac = clean_label(ac_id.and_then(|id| refs.age_classifications.get(&id)).map(String::as_str));
        let ed = clean_label(ed_id.and_then(|id| refs.educations.get(&id)).map(String::as_str));
        let occ = clean_label(occ_id.and_then(|id| refs.occupations.get(&id)).map(String::as_str));
        let prof = clean_label(refs.professions.get(&prof_id).map(String::as_str));
        let inc = clean_label(inc_id.and_then(|id| refs.incomes.get(&id)).map(String::as_str));
        let idt = clean_label(refs.identification_types.get(&idt_id).map(String::as_str));

        *gender_counts.entry(g.clone()).or_insert(0) += 1;
        *religion_counts.entry(r.clone()).or_insert(0) += 1;
        *marital_counts.entry(ms.clone()).or_insert(0) += 1;
        *age_class_counts.entry(ac).or_insert(0) += 1;
        *education_counts.entry(ed).or_insert(0) += 1;
        *occupation_counts.entry(occ).or_insert(0) += 1;
        *profession_counts.entry(prof).or_insert(0) += 1;
        *income_counts.entry(inc).or_insert(0) += 1;
        *id_type_counts.entry(idt).or_insert(0) += 1;

        if ms != UNKNOWN_KEY && g != UNKNOWN_KEY {
            *mg_counts.entry((ms.clone(), g.clone())).or_insert(0) += 1;
        }
        if r != UNKNOWN_KEY && g != UNKNOWN_KEY {
            *rg_counts.entry((r.clone(), g.clone())).or_insert(0) += 1;
        }
        if ms != UNKNOWN_KEY
            && let Some((_, ay_id)) = ind_latest_cohort.get(&iid)
        {
            let coh = clean_label(ay_name_map.get(ay_id).map(String::as_str));
            if coh != UNKNOWN_KEY {
                *mc_counts.entry((coh, ms)).or_insert(0) += 1;
            }
        }

        if let Some(age) = compute_age_years(birth_date, today) {
            ages.push(age);
            let idx = match age {
                ..19 => 0,
                19..=21 => 1,
                22..=24 => 2,
                25..=29 => 3,
                30..=39 => 4,
                _ => 5,
            };
            age_buckets[idx] += 1;
        }

        if is_sn {
            special_need += 1;
        }
        if is_kip {
            kip_kps += 1;
        }
        if is_dec.unwrap_or(false) {
            deceased += 1;
        }

        if let Some(pid) = first_province_by_ind.get(&iid) {
            let p_name = clean_label(prov_name_map.get(pid).map(String::as_str));
            if p_name != UNKNOWN_KEY {
                *province_counts.entry(p_name).or_insert(0) += 1;
            }
        }
    }

    ages.sort_unstable();
    let known_age = ages.len() as i64;
    let ages_f64: Vec<f64> = ages.iter().map(|&a| a as f64).collect();
    let age_summary = AgeSummary {
        buckets: if known_age > 0 {
            vec![
                ChartSlice { name: "< 19".into(), value: age_buckets[0] as f64 },
                ChartSlice { name: "19–21".into(), value: age_buckets[1] as f64 },
                ChartSlice { name: "22–24".into(), value: age_buckets[2] as f64 },
                ChartSlice { name: "25–29".into(), value: age_buckets[3] as f64 },
                ChartSlice { name: "30–39".into(), value: age_buckets[4] as f64 },
                ChartSlice { name: "40+".into(), value: age_buckets[5] as f64 },
            ]
        } else {
            Vec::new()
        },
        average: (known_age > 0).then(|| round1(ages.iter().sum::<i64>() as f64 / known_age as f64)),
        median: median_f64(&ages_f64).map(round1),
        min: ages.first().copied(),
        max: ages.last().copied(),
        known_count: known_age,
    };

    let gender = slices_from_map(gender_counts);
    let religion = slices_from_map(religion_counts);
    let marital_status = slices_from_map(marital_counts);
    let age_classification = slices_from_map(age_class_counts);
    let education = slices_from_map(education_counts);
    let occupation = slices_from_map(occupation_counts);
    let profession = slices_from_map(profession_counts);
    let income = slices_from_map(income_counts);
    let identification_type = slices_from_map(id_type_counts);
    let residence_province = slices_from_map(province_counts);

    let to_pairs = |m: HashMap<(String, String), i64>| -> Vec<(String, String, i64)> {
        m.into_iter().map(|((c, s), v)| (c, s, v)).collect()
    };
    let marital_status_by_gender = build_cross_tab(&to_pairs(mg_counts), false, 8);
    let marital_status_by_cohort = build_cross_tab(&to_pairs(mc_counts), true, 10);
    let religion_by_gender = build_cross_tab(&to_pairs(rg_counts), false, 8);

    let known_count = |slices: &[ChartSlice]| -> i64 {
        slices
            .iter()
            .filter(|s| s.name != UNKNOWN_KEY)
            .map(|s| s.value as i64)
            .sum()
    };

    let mut completeness_items: Vec<CompletenessItem> = if sampled > 0 {
        [
            ("gender", known_count(&gender)),
            ("religion", known_count(&religion)),
            ("maritalStatus", known_count(&marital_status)),
            ("birthDate", known_age),
            ("education", known_count(&education)),
            ("occupation", known_count(&occupation)),
            ("income", known_count(&income)),
            ("identificationType", known_count(&identification_type)),
        ]
        .into_iter()
        .map(|(key, known)| CompletenessItem {
            key: key.to_string(),
            known,
            total: sampled,
            pct: round1((known as f64 / sampled as f64) * 100.0),
        })
        .collect()
    } else {
        Vec::new()
    };
    completeness_items.sort_by(|a, b| {
        a.pct
            .partial_cmp(&b.pct)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| a.key.cmp(&b.key))
    });
    let overall_pct = if completeness_items.is_empty() {
        0.0
    } else {
        round1(completeness_items.iter().map(|i| i.pct).sum::<f64>() / completeness_items.len() as f64)
    };

    Ok(IndividualDemographicsChart {
        total_students,
        fetched_students: total_students,
        feeder_synced_students,
        registered_students,
        nisn_students,
        demographic_sample: DemographicSampleInfo {
            sampled,
            total: total_students.max(sampled),
            is_sampled: false,
        },
        marital_status,
        marital_status_by_gender,
        marital_status_by_cohort,
        religion,
        religion_by_gender,
        gender,
        age: age_summary,
        age_classification,
        education,
        occupation,
        profession,
        income,
        identification_type,
        residence_province,
        flags: DemographicFlags {
            special_need,
            kip_kps,
            deceased,
        },
        completeness: CompletenessSummary {
            items: completeness_items,
            overall_pct,
        },
    })
}

/// Core multi-period trends & distributions shared by Institution and Unit dashboards.
pub struct CoreUnitTrends {
    pub x_axis: Vec<String>,
    pub student_by_status: Vec<(String, Vec<f64>)>,
    pub student_by_gender: Vec<(String, Vec<f64>)>,
    pub student_by_religion: Vec<(String, Vec<f64>)>,
    pub avg_gpa_by_year: Vec<f64>,
    pub student_regions: Vec<ChartSlice>,
    pub course_categories: Vec<ChartSlice>,
    pub lecturer_groups: Vec<ChartSlice>,
    pub lecturer_ranks: Vec<ChartSlice>,
}

/// Fetches all core trend lines & distributions for `unit_ids` using SeaORM `GROUP BY` and
/// projected queries executed in parallel (zero raw SQL).
pub async fn fetch_core_unit_trends(
    db: &DatabaseConnection,
    unit_ids: &[Uuid],
) -> Result<CoreUnitTrends, StatusError> {
    if unit_ids.is_empty() {
        return Ok(CoreUnitTrends {
            x_axis: Vec::new(),
            student_by_status: Vec::new(),
            student_by_gender: Vec::new(),
            student_by_religion: Vec::new(),
            avg_gpa_by_year: Vec::new(),
            student_regions: Vec::new(),
            course_categories: Vec::new(),
            lecturer_groups: Vec::new(),
            lecturer_ranks: Vec::new(),
        });
    }

    // 1. DB-side GROUP BY (academic_year_id, status_id)
    let status_group_fut = students::Entity::find()
        .filter(students::Column::DeletedAt.is_null())
        .filter(students::Column::UnitId.is_in(unit_ids.iter().copied()))
        .select_only()
        .column(students::Column::AcademicYearId)
        .column(students::Column::StatusId)
        .column_as(students::Column::Id.count(), "cnt")
        .group_by(students::Column::AcademicYearId)
        .group_by(students::Column::StatusId)
        .into_tuple::<(Uuid, Uuid, i64)>()
        .all(db);

    // 2. DB-side JOIN + GROUP BY (academic_year_id, gender_id)
    let gender_group_fut = students::Entity::find()
        .filter(students::Column::DeletedAt.is_null())
        .filter(students::Column::UnitId.is_in(unit_ids.iter().copied()))
        .join(JoinType::InnerJoin, students::Relation::Individual.def())
        .filter(individual::Column::DeletedAt.is_null())
        .select_only()
        .column(students::Column::AcademicYearId)
        .column(individual::Column::GenderId)
        .expr_as(Func::count(Expr::col((students::Entity, students::Column::Id))), "cnt")
        .group_by(students::Column::AcademicYearId)
        .group_by(individual::Column::GenderId)
        .into_tuple::<(Uuid, Uuid, i64)>()
        .all(db);

    // 3. DB-side JOIN + GROUP BY (academic_year_id, religion_id)
    let religion_group_fut = students::Entity::find()
        .filter(students::Column::DeletedAt.is_null())
        .filter(students::Column::UnitId.is_in(unit_ids.iter().copied()))
        .join(JoinType::InnerJoin, students::Relation::Individual.def())
        .filter(individual::Column::DeletedAt.is_null())
        .select_only()
        .column(students::Column::AcademicYearId)
        .column(individual::Column::ReligionId)
        .expr_as(Func::count(Expr::col((students::Entity, students::Column::Id))), "cnt")
        .group_by(students::Column::AcademicYearId)
        .group_by(individual::Column::ReligionId)
        .into_tuple::<(Uuid, Uuid, i64)>()
        .all(db);

    // 4. DB-side SUM/COUNT(grand_cumulative_index) grouped by unit_activity_id -> mapped to academic_year_id
    let gpa_by_ua_fut = student_activities::Entity::find()
        .filter(student_activities::Column::DeletedAt.is_null())
        .filter(student_activities::Column::GrandCumulativeIndex.gt(0.0))
        .join(JoinType::InnerJoin, student_activities::Relation::Students.def())
        .filter(students::Column::DeletedAt.is_null())
        .filter(students::Column::UnitId.is_in(unit_ids.iter().copied()))
        .select_only()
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
        .group_by(student_activities::Column::UnitActivityId)
        .into_tuple::<(Uuid, Option<f64>, i64)>()
        .all(db);

    // 5. Projected student individual codes (for NIK 4-digit regency lookup)
    let nik_codes_fut = students::Entity::find()
        .filter(students::Column::DeletedAt.is_null())
        .filter(students::Column::UnitId.is_in(unit_ids.iter().copied()))
        .join(JoinType::InnerJoin, students::Relation::Individual.def())
        .filter(individual::Column::DeletedAt.is_null())
        .select_only()
        .column(individual::Column::Code)
        .into_tuple::<String>()
        .all(db);

    // 6. Projected courses for category distribution
    let courses_fut = courses::Entity::find()
        .filter(courses::Column::DeletedAt.is_null())
        .filter(courses::Column::UnitId.is_in(unit_ids.iter().copied()))
        .select_only()
        .column(courses::Column::VarietyId)
        .column(courses::Column::GroupId)
        .column(courses::Column::LectureCredit)
        .column(courses::Column::PracticeCredit)
        .into_tuple::<(Uuid, Option<Uuid>, f64, f64)>()
        .all(db);

    // 7. Staff -> employee -> lecturer IDs & homebase lecturer IDs (for academic group/rank)
    let staff_emp_ids_fut = staffes::Entity::find()
        .filter(staffes::Column::DeletedAt.is_null())
        .filter(staffes::Column::UnitId.is_in(unit_ids.iter().copied()))
        .select_only()
        .column(staffes::Column::EmployeeId)
        .into_tuple::<Uuid>()
        .all(db);

    let hb_lec_ids_fut = homebases::Entity::find()
        .filter(homebases::Column::DeletedAt.is_null())
        .filter(homebases::Column::UnitId.is_in(unit_ids.iter().copied()))
        .select_only()
        .column(homebases::Column::LecturerId)
        .into_tuple::<Uuid>()
        .all(db);

    // 8. Reference tables in parallel
    let ay_ref_fut = academic_years::Entity::find()
        .filter(academic_years::Column::DeletedAt.is_null())
        .select_only()
        .column(academic_years::Column::Id)
        .column(academic_years::Column::Name)
        .column(academic_years::Column::FeederName)
        .into_tuple::<(Uuid, String, String)>()
        .all(db);
    let status_ref_fut = student_statuses::Entity::find()
        .filter(student_statuses::Column::DeletedAt.is_null())
        .select_only()
        .column(student_statuses::Column::Id)
        .column(student_statuses::Column::Code)
        .column(student_statuses::Column::Name)
        .into_tuple::<(Uuid, i32, String)>()
        .all(db);
    let gender_ref_fut = gender::Entity::find()
        .filter(gender::Column::DeletedAt.is_null())
        .select_only()
        .column(gender::Column::Id)
        .column(gender::Column::Code)
        .column(gender::Column::Name)
        .into_tuple::<(Uuid, i32, String)>()
        .all(db);
    let religion_ref_fut = religion::Entity::find()
        .filter(religion::Column::DeletedAt.is_null())
        .select_only()
        .column(religion::Column::Id)
        .column(religion::Column::Code)
        .column(religion::Column::Name)
        .into_tuple::<(Uuid, i32, String)>()
        .all(db);
    let variety_ref_fut = course_varieties::Entity::find()
        .filter(course_varieties::Column::DeletedAt.is_null())
        .select_only()
        .column(course_varieties::Column::Id)
        .column(course_varieties::Column::Name)
        .into_tuple::<(Uuid, String)>()
        .all(db);
    let cgroup_ref_fut = course_groups::Entity::find()
        .filter(course_groups::Column::DeletedAt.is_null())
        .select_only()
        .column(course_groups::Column::Id)
        .column(course_groups::Column::Name)
        .into_tuple::<(Uuid, String)>()
        .all(db);

    let (
        status_groups,
        gender_groups,
        religion_groups,
        gpa_by_ua,
        nik_codes,
        course_rows,
        staff_emp_ids,
        hb_lec_ids,
        ay_refs,
        status_refs,
        gender_refs,
        religion_refs,
        variety_refs,
        cgroup_refs,
    ) = tokio::try_join!(
        status_group_fut,
        gender_group_fut,
        religion_group_fut,
        gpa_by_ua_fut,
        nik_codes_fut,
        courses_fut,
        staff_emp_ids_fut,
        hb_lec_ids_fut,
        ay_ref_fut,
        status_ref_fut,
        gender_ref_fut,
        religion_ref_fut,
        variety_ref_fut,
        cgroup_ref_fut,
    )
    .map_err(internal)?;

    // Second wave (parallel): unit_activities -> academic_year_id, regencies, lecturer groups & ranks
    let ua_ids: Vec<Uuid> = gpa_by_ua.iter().map(|(id, _, _)| *id).collect();
    let ua_fut = async {
        if ua_ids.is_empty() {
            return Ok(Vec::new());
        }
        campaign_activities::Entity::find()
            .filter(campaign_activities::Column::DeletedAt.is_null())
            .filter(campaign_activities::Column::Id.is_in(ua_ids))
            .select_only()
            .column(campaign_activities::Column::Id)
            .column(campaign_activities::Column::AcademicYearId)
            .into_tuple::<(Uuid, Uuid)>()
            .all(db)
            .await
    };

    // Extract 4-digit NIK prefixes to filter `location.regencies` cleanly
    let mut prefix_counts: HashMap<String, i64> = HashMap::new();
    let mut search_codes: HashSet<String> = HashSet::new();
    for code in nik_codes {
        let clean: String = code.chars().filter(|c| c.is_ascii_alphanumeric()).collect();
        if clean.len() >= 4 {
            let p = &clean[..4];
            *prefix_counts.entry(p.to_string()).or_insert(0) += 1;
            search_codes.insert(p.to_string());
            search_codes.insert(format!("{}.{}", &p[0..2], &p[2..4]));
        }
    }
    let regency_fut = async {
        if search_codes.is_empty() {
            return Ok(Vec::new());
        }
        regencies::Entity::find()
            .filter(regencies::Column::DeletedAt.is_null())
            .filter(regencies::Column::Code.is_in(search_codes))
            .select_only()
            .column(regencies::Column::Code)
            .column(regencies::Column::Name)
            .into_tuple::<(Option<String>, Option<String>)>()
            .all(db)
            .await
    };

    // Lecturer groups (staff -> employee -> lecturer -> academic_groups GROUP BY group_id)
    let unique_emp_ids: Vec<Uuid> = staff_emp_ids
        .into_iter()
        .filter(|id| !id.is_nil())
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();
    let lec_groups_fut = async {
        if unique_emp_ids.is_empty() {
            return Ok(Vec::new());
        }
        let ind_ids: Vec<Uuid> = employees::Entity::find()
            .filter(employees::Column::DeletedAt.is_null())
            .filter(employees::Column::Id.is_in(unique_emp_ids))
            .select_only()
            .column(employees::Column::IndividualId)
            .into_tuple::<Uuid>()
            .all(db)
            .await?
            .into_iter()
            .filter(|id| !id.is_nil())
            .collect();
        if ind_ids.is_empty() {
            return Ok(Vec::new());
        }
        let lec_ids: Vec<Uuid> = lecturers::Entity::find()
            .filter(lecturers::Column::DeletedAt.is_null())
            .filter(lecturers::Column::IndividualId.is_in(ind_ids))
            .select_only()
            .column(lecturers::Column::Id)
            .into_tuple::<Uuid>()
            .all(db)
            .await?;
        if lec_ids.is_empty() {
            return Ok(Vec::new());
        }
        let grouped = academic_groups::Entity::find()
            .filter(academic_groups::Column::DeletedAt.is_null())
            .filter(academic_groups::Column::LecturerId.is_in(lec_ids))
            .select_only()
            .column(academic_groups::Column::GroupId)
            .column_as(academic_groups::Column::Id.count(), "cnt")
            .group_by(academic_groups::Column::GroupId)
            .into_tuple::<(Uuid, i64)>()
            .all(db)
            .await?;
        let group_ids: Vec<Uuid> = grouped.iter().map(|(gid, _)| *gid).collect();
        if group_ids.is_empty() {
            return Ok(Vec::new());
        }
        let names: HashMap<Uuid, String> = lecturer_groups_ref::Entity::find()
            .filter(lecturer_groups_ref::Column::DeletedAt.is_null())
            .filter(lecturer_groups_ref::Column::Id.is_in(group_ids))
            .select_only()
            .column(lecturer_groups_ref::Column::Id)
            .column(lecturer_groups_ref::Column::Name)
            .into_tuple::<(Uuid, String)>()
            .all(db)
            .await?
            .into_iter()
            .collect();
        Ok::<_, sea_orm::DbErr>(
            grouped
                .into_iter()
                .filter_map(|(gid, cnt)| {
                    names.get(&gid).map(|name| ChartSlice {
                        name: name.clone(),
                        value: cnt as f64,
                    })
                })
                .collect::<Vec<_>>(),
        )
    };

    // Lecturer ranks (homebase lecturers -> academic_ranks GROUP BY rank_id)
    let unique_hb_lec_ids: Vec<Uuid> = hb_lec_ids
        .into_iter()
        .filter(|id| !id.is_nil())
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();
    let lec_ranks_fut = async {
        if unique_hb_lec_ids.is_empty() {
            return Ok(Vec::new());
        }
        let grouped = academic_ranks::Entity::find()
            .filter(academic_ranks::Column::DeletedAt.is_null())
            .filter(academic_ranks::Column::LecturerId.is_in(unique_hb_lec_ids))
            .select_only()
            .column(academic_ranks::Column::RankId)
            .column_as(academic_ranks::Column::Id.count(), "cnt")
            .group_by(academic_ranks::Column::RankId)
            .into_tuple::<(Uuid, i64)>()
            .all(db)
            .await?;
        let rank_ids: Vec<Uuid> = grouped.iter().map(|(rid, _)| *rid).collect();
        if rank_ids.is_empty() {
            return Ok(Vec::new());
        }
        let names: HashMap<Uuid, String> = lecturer_ranks_ref::Entity::find()
            .filter(lecturer_ranks_ref::Column::DeletedAt.is_null())
            .filter(lecturer_ranks_ref::Column::Id.is_in(rank_ids))
            .select_only()
            .column(lecturer_ranks_ref::Column::Id)
            .column(lecturer_ranks_ref::Column::Name)
            .into_tuple::<(Uuid, String)>()
            .all(db)
            .await?
            .into_iter()
            .collect();
        Ok::<_, sea_orm::DbErr>(
            grouped
                .into_iter()
                .filter_map(|(rid, cnt)| {
                    names.get(&rid).map(|name| ChartSlice {
                        name: name.clone(),
                        value: cnt as f64,
                    })
                })
                .collect::<Vec<_>>(),
        )
    };

    let (ua_rows, regency_rows, lecturer_groups, lecturer_ranks) =
        tokio::try_join!(ua_fut, regency_fut, lec_groups_fut, lec_ranks_fut).map_err(internal)?;

    // Build sorted xAxis academic years
    let used_ay_ids: HashSet<Uuid> = status_groups.iter().map(|(ay_id, _, _)| *ay_id).collect();
    let mut years: Vec<(Uuid, String, String)> = if !used_ay_ids.is_empty() {
        ay_refs
            .into_iter()
            .filter(|(id, _, _)| used_ay_ids.contains(id))
            .collect()
    } else {
        let mut all = ay_refs;
        all.sort_by(|a, b| b.2.cmp(&a.2));
        all.truncate(13);
        all
    };
    years.sort_by(|a, b| a.2.cmp(&b.2).then_with(|| a.1.cmp(&b.1)));

    let x_axis: Vec<String> = years
        .iter()
        .map(|(_, name, feeder)| {
            if !feeder.trim().is_empty() {
                feeder.clone()
            } else {
                name.clone()
            }
        })
        .collect();
    let ay_index: HashMap<Uuid, usize> = years
        .iter()
        .enumerate()
        .map(|(idx, (id, _, _))| (*id, idx))
        .collect();

    // Map reference IDs to (sort_code, name)
    let status_map: HashMap<Uuid, (i32, String)> =
        status_refs.into_iter().map(|(id, code, name)| (id, (code, name))).collect();
    let gender_map: HashMap<Uuid, (i32, String)> =
        gender_refs.into_iter().map(|(id, code, name)| (id, (code, name))).collect();
    let religion_map: HashMap<Uuid, (i32, String)> =
        religion_refs.into_iter().map(|(id, code, name)| (id, (code, name))).collect();

    let assemble = |rows: Vec<(Uuid, Uuid, i64)>, ref_map: &HashMap<Uuid, (i32, String)>| {
        let mut acc: BTreeMap<(i32, String), Vec<f64>> = BTreeMap::new();
        for (ay_id, ref_id, cnt) in rows {
            let Some(&idx) = ay_index.get(&ay_id) else {
                continue;
            };
            let Some((code, name)) = ref_map.get(&ref_id) else {
                continue;
            };
            let entry = acc
                .entry((*code, name.clone()))
                .or_insert_with(|| vec![0.0; years.len()]);
            entry[idx] += cnt as f64;
        }
        acc.into_iter().map(|((_, name), vals)| (name, vals)).collect()
    };

    let student_by_status = assemble(status_groups, &status_map);
    let student_by_gender = assemble(gender_groups, &gender_map);
    let student_by_religion = assemble(religion_groups, &religion_map);

    // Average GPA per academic year (weighted across unit_activities of the same academic_year)
    let ua_to_ay: HashMap<Uuid, Uuid> = ua_rows.into_iter().collect();
    let mut gpa_sums = vec![0.0f64; years.len()];
    let mut gpa_cnts = vec![0i64; years.len()];
    for (ua_id, sum_gpa, cnt) in gpa_by_ua {
        if let Some(ay_id) = ua_to_ay.get(&ua_id)
            && let Some(&idx) = ay_index.get(ay_id)
            && cnt > 0
        {
            gpa_sums[idx] += sum_gpa.unwrap_or(0.0);
            gpa_cnts[idx] += cnt;
        }
    }
    let avg_gpa_by_year: Vec<f64> = gpa_sums
        .into_iter()
        .zip(gpa_cnts)
        .map(|(s, c)| if c > 0 { round2(s / c as f64) } else { 0.0 })
        .collect();

    // Regency distribution
    let mut regency_by_code: HashMap<String, String> = HashMap::new();
    for (code, name) in regency_rows {
        if let (Some(c), Some(n)) = (code, name) {
            regency_by_code.entry(c.replace('.', "")).or_insert(n);
        }
    }
    let mut regency_counts: HashMap<String, i64> = HashMap::new();
    for (prefix, cnt) in prefix_counts {
        if let Some(name) = regency_by_code.get(&prefix) {
            *regency_counts.entry(name.clone()).or_insert(0) += cnt;
        }
    }
    let student_regions = slices_from_map(regency_counts);

    // Course categories
    let var_map: HashMap<Uuid, String> = variety_refs.into_iter().collect();
    let cg_map: HashMap<Uuid, String> = cgroup_refs.into_iter().collect();
    let mut cat_counts: HashMap<String, i64> = HashMap::new();
    for (var_id, grp_id, lec, pra) in course_rows {
        let name = if !var_id.is_nil() {
            var_map.get(&var_id).map(|s| s.trim().to_string()).unwrap_or_default()
        } else {
            String::new()
        };
        let name = if !name.is_empty() {
            name
        } else if let Some(gid) = grp_id {
            cg_map.get(&gid).map(|s| s.trim().to_string()).unwrap_or_default()
        } else {
            String::new()
        };
        let name = if !name.is_empty() {
            name
        } else if pra > 0.0 && lec <= 0.0 {
            "Mata Kuliah Praktik".to_string()
        } else if lec > 0.0 && pra <= 0.0 {
            "Matakuliah Teori".to_string()
        } else if lec > 0.0 && pra > 0.0 {
            "Teori & Praktik".to_string()
        } else {
            "Wajib".to_string()
        };
        *cat_counts.entry(name).or_insert(0) += 1;
    }

    Ok(CoreUnitTrends {
        x_axis,
        student_by_status,
        student_by_gender,
        student_by_religion,
        avg_gpa_by_year,
        student_regions,
        course_categories: slices_from_map(cat_counts),
        lecturer_groups: sort_slices(lecturer_groups),
        lecturer_ranks: sort_slices(lecturer_ranks),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_active_student_and_inactive_lecturer_statuses() {
        assert!(is_active_student_status("Aktif"));
        assert!(is_active_student_status("Mahasiswa Aktif"));
        assert!(!is_active_student_status("Non-Aktif"));
        assert!(!is_active_student_status("Tidak Aktif"));
        assert!(!is_active_student_status("Lulus"));
        assert!(!is_active_student_status("Cuti"));

        assert!(!is_inactive_lecturer_status("Aktif"));
        assert!(!is_inactive_lecturer_status("Tugas Belajar"));
        assert!(is_inactive_lecturer_status("Non-Aktif"));
        assert!(is_inactive_lecturer_status("Tidak Aktif"));
        assert!(is_inactive_lecturer_status("Pensiun"));
        assert!(is_inactive_lecturer_status("Keluar"));
    }

    #[test]
    fn classifies_study_program_unit_types() {
        assert!(is_study_program_type(Some(5), Some("Fakultas")));
        assert!(!is_study_program_type(Some(4), Some("Program Studi")));
        assert!(is_study_program_type(None, Some("Program Studi")));
        assert!(!is_study_program_type(None, Some("FAKULTAS-UNIT PENGELOLA PROGRAM STUDI")));
    }

    #[test]
    fn trims_trailing_empty_categories_and_empty_series() {
        let line = ChartLineData {
            categories: vec!["20211".into(), "20221".into(), "20231".into()],
            series: vec![
                ChartLineSeries { name: "Aktif".into(), values: vec![10.0, 20.0, 0.0] },
                ChartLineSeries { name: "Kosong".into(), values: vec![0.0, 0.0, 0.0] },
            ],
        };
        let trimmed = trim_trailing_empty(Some(line)).unwrap();
        assert_eq!(trimmed.categories, vec!["20211", "20221"]);
        assert_eq!(trimmed.series.len(), 1);
        assert_eq!(trimmed.series[0].name, "Aktif");
        assert_eq!(trimmed.series[0].values, vec![10.0, 20.0]);
    }
}
