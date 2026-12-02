//! The grade sheet of one class: its components, the unit's grade scale and every student's marks.
//! See `services::grading`.

use salvo::oapi::ToSchema;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// One grade component of the class (a `teach_evaluations` row)
#[derive(Serialize, Deserialize, ToSchema, Debug, Clone, PartialEq)]
pub struct SheetEvaluation {
    pub id: Uuid,
    pub name: String,
    /// Percentage of the final mark
    pub weight: f64,
    pub thread: i32,
}

/// One row of the unit's grade scale
#[derive(Serialize, Deserialize, ToSchema, Debug, Clone, PartialEq)]
pub struct SheetGrade {
    pub id: Uuid,
    pub alphabet_code: Option<String>,
    pub name: String,
    /// Grade point
    pub grade: f64,
    pub minimum: f64,
    pub maximum: f64,
}

/// A student's mark for one component, 0 to 100
#[derive(Serialize, Deserialize, ToSchema, Debug, Clone, PartialEq)]
pub struct ComponentMark {
    pub evaluation_id: Uuid,
    pub mark: f64,
}

#[derive(Serialize, Deserialize, ToSchema, Debug, Clone)]
pub struct SheetRow {
    pub detail_activity_id: Uuid,
    pub student_code: Option<String>,
    pub student_name: Option<String>,
    /// The grade is final and can no longer change
    pub is_lock: bool,
    /// One per component of the class
    pub marks: Vec<ComponentMark>,
    /// Final mark, 0 to 100
    pub mark: f64,
    pub grade_id: Option<Uuid>,
}

#[derive(Serialize, Deserialize, ToSchema, Debug, Clone)]
pub struct GradeSheetResponse {
    pub teach_id: Uuid,
    pub teach_name: Option<String>,
    pub course_code: Option<String>,
    pub course_name: Option<String>,
    pub course_credit: Option<f64>,
    pub academic_year: Option<String>,
    /// The study program locked the class: nothing on the sheet may change
    pub class_locked: bool,
    /// Sum of the component weights; the class can be finalised only at 100
    pub total_weight: f64,
    pub evaluations: Vec<SheetEvaluation>,
    pub scale: Vec<SheetGrade>,
    pub rows: Vec<SheetRow>,
}

#[derive(Serialize, Deserialize, ToSchema, Debug, Clone)]
pub struct SheetRowInput {
    pub detail_activity_id: Uuid,
    pub marks: Vec<ComponentMark>,
}

#[derive(Serialize, Deserialize, ToSchema, Debug, Clone)]
pub struct SaveGradeSheetRequest {
    pub rows: Vec<SheetRowInput>,
}

#[derive(Serialize, Deserialize, ToSchema, Debug, Clone)]
pub struct SaveGradeSheetResponse {
    pub saved: Vec<Uuid>,
    /// Rows not saved: unknown to the class, or already final
    pub failed: Vec<Uuid>,
    pub sheet: GradeSheetResponse,
}
