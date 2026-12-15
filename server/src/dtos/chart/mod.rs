use salvo::oapi::ToSchema;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::dtos::institution::master::units::UnitDashboardResponse;
use crate::dtos::person::master::individual::IndividualStatisticsResponse;

// ── Shared Chart Primitives ──────────────────────────────────────────────────

#[derive(Serialize, Deserialize, ToSchema, Debug, Clone, PartialEq)]
pub struct ChartSlice {
    pub name: String,
    pub value: f64,
}

#[derive(Serialize, Deserialize, ToSchema, Debug, Clone, PartialEq)]
pub struct ChartLineSeries {
    pub name: String,
    pub values: Vec<f64>,
}

#[derive(Serialize, Deserialize, ToSchema, Debug, Clone, PartialEq)]
pub struct ChartLineData {
    pub categories: Vec<String>,
    pub series: Vec<ChartLineSeries>,
}

#[derive(Serialize, Deserialize, ToSchema, Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DemographicSampleInfo {
    pub sampled: i64,
    pub total: i64,
    pub is_sampled: bool,
}

#[derive(Serialize, Deserialize, ToSchema, Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct AgeSummary {
    pub buckets: Vec<ChartSlice>,
    pub average: Option<f64>,
    pub median: Option<f64>,
    pub min: Option<i64>,
    pub max: Option<i64>,
    pub known_count: i64,
}

#[derive(Serialize, Deserialize, ToSchema, Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct CompletenessItem {
    pub key: String,
    pub pct: f64,
    pub known: i64,
    pub total: i64,
}

#[derive(Serialize, Deserialize, ToSchema, Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct CompletenessSummary {
    pub items: Vec<CompletenessItem>,
    pub overall_pct: f64,
}

#[derive(Serialize, Deserialize, ToSchema, Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DemographicFlags {
    pub special_need: i64,
    pub kip_kps: i64,
    pub deceased: i64,
}

#[derive(Serialize, Deserialize, ToSchema, Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct IndividualDemographicsChart {
    pub total_students: i64,
    pub fetched_students: i64,
    pub feeder_synced_students: i64,
    pub registered_students: i64,
    pub nisn_students: i64,
    pub demographic_sample: DemographicSampleInfo,
    pub marital_status: Vec<ChartSlice>,
    pub marital_status_by_gender: Option<ChartLineData>,
    pub marital_status_by_cohort: Option<ChartLineData>,
    pub religion: Vec<ChartSlice>,
    pub religion_by_gender: Option<ChartLineData>,
    pub gender: Vec<ChartSlice>,
    pub age: AgeSummary,
    pub age_classification: Vec<ChartSlice>,
    pub education: Vec<ChartSlice>,
    pub occupation: Vec<ChartSlice>,
    pub profession: Vec<ChartSlice>,
    pub income: Vec<ChartSlice>,
    pub identification_type: Vec<ChartSlice>,
    pub residence_province: Vec<ChartSlice>,
    pub flags: DemographicFlags,
    pub completeness: CompletenessSummary,
}

// ── 1. Administrator Charts ──────────────────────────────────────────────────

#[derive(Serialize, Deserialize, ToSchema, Debug, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct AdministratorCountsChart {
    pub users: i64,
    pub roles: i64,
    pub permissions: i64,
    pub individuals: i64,
    pub institutions: i64,
    pub units: i64,
    pub employees: i64,
    pub staff: i64,
    pub students: i64,
    pub lecturers: i64,
    pub candidates: i64,
    pub courses: i64,
    pub curriculums: i64,
    pub teaches: i64,
    pub student_activities: i64,
    pub detail_activities: i64,
    pub submissions: i64,
    pub survey_conducts: i64,
    pub archives: i64,
    pub buildings: i64,
    pub rooms: i64,
}

#[derive(Serialize, Deserialize, ToSchema, Debug, Clone)]
pub struct AdministratorInstitutionOption {
    pub id: Uuid,
    pub name: String,
    pub code: String,
    pub active: bool,
}

#[derive(Serialize, Deserialize, ToSchema, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AdministratorUnitBreakdown {
    pub by_type: Vec<ChartSlice>,
    pub active: i64,
    pub inactive: i64,
}

#[derive(Serialize, Deserialize, ToSchema, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AdministratorFeederParityRow {
    pub name: String,
    pub app: i64,
    pub feeder: i64,
    pub diff: i64,
    pub coverage_pct: Option<f64>,
}

#[derive(Serialize, Deserialize, ToSchema, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AdministratorKnowledgeSummary {
    pub items: Vec<ChartSlice>,
    pub total_chunks: i64,
    pub indexed_docs: i64,
    pub unindexed_docs: i64,
    pub queue_length: i64,
    pub docling_available: bool,
}

#[derive(Serialize, Deserialize, ToSchema, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AdministratorSystemChart {
    pub institutions: Vec<AdministratorInstitutionOption>,
    pub units: AdministratorUnitBreakdown,
    pub total_units: i64,
    pub feeder_parity: Vec<AdministratorFeederParityRow>,
    pub knowledge: AdministratorKnowledgeSummary,
}

#[derive(Serialize, Deserialize, ToSchema, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AdministratorChartResponse {
    pub counts: AdministratorCountsChart,
    pub system: AdministratorSystemChart,
    pub person_statistics: IndividualStatisticsResponse,
}

// ── 2. Institution Charts ────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, ToSchema, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct InstitutionSummaryChart {
    pub units: i64,
    pub students: i64,
    pub activities: i64,
    pub candidates: i64,
    pub students_by_unit: Vec<ChartSlice>,
    pub students_by_status: Vec<ChartSlice>,
}

#[derive(Serialize, Deserialize, ToSchema, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct InstitutionTotalsChart {
    pub programs: i64,
    pub active: i64,
    pub feeder_synced: i64,
    pub students: i64,
    pub active_students: i64,
    pub courses: i64,
    pub credits: f64,
    pub curricula: i64,
    pub staff: i64,
    pub lecturers: i64,
    pub student_lecturer_ratio: Option<f64>,
    pub gpa: Option<f64>,
    pub weighted_gpa: Option<f64>,
}

#[derive(Serialize, Deserialize, ToSchema, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct InstitutionProgramScorecard {
    pub id: Uuid,
    pub name: String,
    pub code: String,
    pub education: String,
    pub parent: String,
    pub active: bool,
    pub feeder_synced: bool,
    pub loaded: bool,
    pub students: i64,
    pub active_students: i64,
    pub latest_students: i64,
    pub courses: i64,
    pub credits: f64,
    pub curricula: i64,
    pub staff: i64,
    pub gpa: Option<f64>,
    pub gpa_prev: Option<f64>,
    pub lecturers: i64,
    pub student_lecturer_ratio: Option<f64>,
}

#[derive(Serialize, Deserialize, ToSchema, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct InstitutionChartResponse {
    pub institution_id: Uuid,
    pub institution_name: String,
    pub failed: i64,
    pub summary: InstitutionSummaryChart,
    pub totals: InstitutionTotalsChart,
    pub student_trend: Option<ChartLineData>,
    pub registrant_trend: Option<ChartLineData>,
    pub gpa_trend: Option<ChartLineData>,
    pub religion_trend: Option<ChartLineData>,
    pub student_regions: Vec<ChartSlice>,
    pub lecturer_groups: Vec<ChartSlice>,
    pub lecturer_ranks: Vec<ChartSlice>,
    pub course_categories: Vec<ChartSlice>,
    pub programs: Vec<InstitutionProgramScorecard>,
    pub demographics: IndividualDemographicsChart,
}

// ── 3. Unit Charts ───────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, ToSchema, Debug, Clone, PartialEq)]
pub struct GpaTierItem {
    pub key: String,
    pub value: i64,
}

#[derive(Serialize, Deserialize, ToSchema, Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct GpaSummary {
    pub tiers: Vec<GpaTierItem>,
    pub mean_ipk: Option<f64>,
    pub median_ipk: Option<f64>,
    pub min_ipk: Option<f64>,
    pub max_ipk: Option<f64>,
    pub cum_laude_pct: Option<f64>,
    pub at_risk_pct: Option<f64>,
    pub recorded_students: i64,
    pub mean_semester_sks: Option<f64>,
    pub mean_cumulative_sks: Option<f64>,
    pub sks_buckets: Vec<ChartSlice>,
    pub ips_vs_ipk_trend: Option<ChartLineData>,
}

#[derive(Serialize, Deserialize, ToSchema, Debug, Clone, PartialEq)]
pub struct CourseCreditMixItem {
    pub key: String,
    pub value: f64,
}

#[derive(Serialize, Deserialize, ToSchema, Debug, Clone, PartialEq)]
pub struct CourseReadinessItem {
    pub key: String,
    pub pct: f64,
    pub count: i64,
}

#[derive(Serialize, Deserialize, ToSchema, Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct CourseQualitySummary {
    pub total_courses: i64,
    pub total_credits: f64,
    pub avg_credits_per_course: Option<f64>,
    pub by_credit_weight: Vec<ChartSlice>,
    pub credit_mix: Vec<CourseCreditMixItem>,
    pub readiness: Vec<CourseReadinessItem>,
    pub feeder_synced: i64,
    pub feeder_sync_pct: f64,
}

#[derive(Serialize, Deserialize, ToSchema, Debug, Clone, PartialEq)]
pub struct OperationsFunnel {
    pub target: i64,
    pub candidates: i64,
    pub passed: i64,
    pub enrolled: i64,
    pub transfer: i64,
}

#[derive(Serialize, Deserialize, ToSchema, Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct OperationsSummary {
    pub total_campaigns: i64,
    pub total_classes: i64,
    pub locked_classes: i64,
    pub open_classes: i64,
    pub total_class_enrolled: i64,
    pub funnel: Option<OperationsFunnel>,
}

#[derive(Serialize, Deserialize, ToSchema, Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct LecturerHomebaseSummary {
    pub homebase_count: i64,
    pub by_contract: Vec<ChartSlice>,
    pub by_status: Vec<ChartSlice>,
}

#[derive(Serialize, Deserialize, ToSchema, Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct UnitDeepChartData {
    pub total_students: i64,
    pub fetched_students: i64,
    pub feeder_synced_students: i64,
    pub registered_students: i64,
    pub nisn_students: i64,
    pub by_status: Vec<ChartSlice>,
    pub by_cohort: Vec<ChartSlice>,
    pub by_selection_type: Vec<ChartSlice>,
    pub by_registration_type: Vec<ChartSlice>,
    pub by_curriculum: Vec<ChartSlice>,
    pub demographic_sample: DemographicSampleInfo,
    pub marital_status: Vec<ChartSlice>,
    pub marital_status_by_gender: Option<ChartLineData>,
    pub marital_status_by_cohort: Option<ChartLineData>,
    pub religion: Vec<ChartSlice>,
    pub religion_by_gender: Option<ChartLineData>,
    pub gender: Vec<ChartSlice>,
    pub age: AgeSummary,
    pub age_classification: Vec<ChartSlice>,
    pub education: Vec<ChartSlice>,
    pub occupation: Vec<ChartSlice>,
    pub profession: Vec<ChartSlice>,
    pub income: Vec<ChartSlice>,
    pub identification_type: Vec<ChartSlice>,
    pub residence_province: Vec<ChartSlice>,
    pub flags: DemographicFlags,
    pub completeness: CompletenessSummary,
    pub activity_status: Vec<ChartSlice>,
    pub financing: Vec<ChartSlice>,
    pub gpa: GpaSummary,
    pub courses: CourseQualitySummary,
    pub operations: OperationsSummary,
    pub lecturers: LecturerHomebaseSummary,
}

#[derive(Serialize, Deserialize, ToSchema, Debug, Clone)]
pub struct UnitChartResponse {
    pub dashboard: UnitDashboardResponse,
    pub deep: UnitDeepChartData,
}

// ── 4. Lecturer Charts ───────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, ToSchema, Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct LecturerYearStat {
    pub year_id: Uuid,
    pub year_name: String,
    pub year_code: i64,
    pub credits: f64,
    pub classes: i64,
    pub planned: i64,
    pub realized: i64,
}

#[derive(Serialize, Deserialize, ToSchema, Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct LecturerTotalsChart {
    pub classes: i64,
    pub credits: f64,
    pub planned: i64,
    pub realized: i64,
    pub completion_rate: Option<i64>,
    pub courses_taught: i64,
    pub academic_advisees: i64,
    pub final_assignment_advisees: i64,
}

#[derive(Serialize, Deserialize, ToSchema, Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct LecturerCreditWeightItem {
    pub credit: f64,
    pub classes: i64,
}

#[derive(Serialize, Deserialize, ToSchema, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct LecturerChartResponse {
    pub lecturer_id: Uuid,
    pub code: String,
    pub nidn: Option<String>,
    pub name: Option<String>,
    pub totals: LecturerTotalsChart,
    pub yearly_trend: Vec<LecturerYearStat>,
    pub classes_by_credit: Vec<LecturerCreditWeightItem>,
    pub most_taught_courses: Vec<ChartSlice>,
}

// ── 5. Student Charts ────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, ToSchema, Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct StudentTrendPoint {
    pub id: Uuid,
    pub label: String,
    pub ips: f64,
    pub ipk: f64,
    pub sks: f64,
    pub total_sks: f64,
}

#[derive(Serialize, Deserialize, ToSchema, Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct StudentTotalsChart {
    pub latest_ipk: f64,
    pub latest_ips: f64,
    pub cumulative_sks: f64,
    pub latest_semester_sks: f64,
    pub semester_count: i64,
    pub adviser_count: i64,
    pub best_semester_ips: Option<f64>,
    pub best_semester_label: Option<String>,
}

#[derive(Serialize, Deserialize, ToSchema, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct StudentChartResponse {
    pub student_id: Uuid,
    pub code: String,
    pub name: String,
    pub totals: StudentTotalsChart,
    pub trend: Vec<StudentTrendPoint>,
}
