//! The grade sheet of a class, from the server's `GradeSheetResponse` (`teaches/{id}/grade-sheet`). The server computes
//! and stores every final mark and grade; the helpers here only preview them while marks are typed, with the same
//! rules (`server/src/services/grading.rs`).

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Default, Deserialize, PartialEq)]
pub struct Evaluation {
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub weight: f64,
}

#[derive(Debug, Clone, Default, Deserialize, PartialEq)]
pub struct Grade {
    pub id: String,
    #[serde(default)]
    pub alphabet_code: Option<String>,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub minimum: f64,
    #[serde(default)]
    pub maximum: f64,
}

impl Grade {
    pub fn letter(&self) -> &str {
        self.alphabet_code.as_deref().map(str::trim).filter(|a| !a.is_empty()).unwrap_or(&self.name)
    }
}

#[derive(Debug, Clone, Default, Deserialize, Serialize, PartialEq)]
pub struct ComponentMark {
    pub evaluation_id: String,
    pub mark: f64,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct SheetRow {
    pub detail_activity_id: String,
    #[serde(default)]
    pub student_code: Option<String>,
    #[serde(default)]
    pub student_name: Option<String>,
    #[serde(default)]
    pub is_lock: bool,
    #[serde(default)]
    pub marks: Vec<ComponentMark>,
    #[serde(default)]
    pub mark: f64,
    #[serde(default)]
    pub grade_id: Option<String>,
}

impl SheetRow {
    pub fn mark_of(&self, evaluation_id: &str) -> f64 {
        self.marks.iter().find(|m| m.evaluation_id == evaluation_id).map_or(0.0, |m| m.mark)
    }
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct GradeSheet {
    pub teach_id: String,
    #[serde(default)]
    pub teach_name: Option<String>,
    #[serde(default)]
    pub course_code: Option<String>,
    #[serde(default)]
    pub course_name: Option<String>,
    #[serde(default)]
    pub course_credit: Option<f64>,
    #[serde(default)]
    pub academic_year: Option<String>,
    #[serde(default)]
    pub class_locked: bool,
    #[serde(default)]
    pub total_weight: f64,
    #[serde(default)]
    pub evaluations: Vec<Evaluation>,
    #[serde(default)]
    pub scale: Vec<Grade>,
    #[serde(default)]
    pub rows: Vec<SheetRow>,
}

impl GradeSheet {
    /// The class can be finalised only when its weights add up to 100
    pub fn weights_valid(&self) -> bool {
        self.total_weight.round() == 100.0
    }

    /// Every grade is final
    pub fn finalised(&self) -> bool {
        !self.rows.is_empty() && self.rows.iter().all(|r| r.is_lock)
    }

    pub fn grade(&self, id: Option<&str>) -> Option<&Grade> {
        id.and_then(|id| self.scale.iter().find(|g| g.id == id))
    }

    /// Final mark of `marks` (by component id): the sum of mark × weight / 100, marks held to 0..100.
    pub fn preview_mark(&self, marks: &HashMap<String, f64>) -> f64 {
        let sum: f64 = self.evaluations.iter().map(|e| clamp(marks.get(&e.id).copied().unwrap_or(0.0)) * e.weight / 100.0).sum();
        (sum * 100.0).round() / 100.0 + 0.0
    }

    /// The scale row a mark falls into; between ranges the highest minimum reached, below the scale the lowest row.
    pub fn preview_grade(&self, mark: f64) -> Option<&Grade> {
        if let Some(hit) = self.scale.iter().find(|g| mark >= g.minimum && mark <= g.maximum) {
            return Some(hit);
        }
        let mut sorted: Vec<&Grade> = self.scale.iter().collect();
        sorted.sort_by(|a, b| a.minimum.total_cmp(&b.minimum));
        sorted.iter().rev().find(|g| mark >= g.minimum).or(sorted.first()).copied()
    }
}

fn clamp(mark: f64) -> f64 {
    if mark.is_nan() { 0.0 } else { mark.clamp(0.0, 100.0) }
}

/// A typed mark: empty is 0, a comma may stand for the decimal point, and it must lie in 0..100.
pub fn parse_mark(text: &str) -> Option<f64> {
    let text = text.trim().replace(',', ".");
    if text.is_empty() {
        return Some(0.0);
    }
    text.parse::<f64>().ok().filter(|m| m.is_finite() && (0.0..=100.0).contains(m))
}

/// A mark as it is shown in an input: no decimals for whole numbers
pub fn mark_text(mark: f64) -> String {
    if mark.fract() == 0.0 { format!("{mark:.0}") } else { format!("{mark}") }
}

/// One row as the server takes it: `{ detail_activity_id, marks: [{ evaluation_id, mark }] }`
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct RowInput {
    pub detail_activity_id: String,
    pub marks: Vec<ComponentMark>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct SaveResult {
    #[serde(default)]
    pub saved: Vec<String>,
    #[serde(default)]
    pub failed: Vec<String>,
    pub sheet: GradeSheet,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sheet() -> GradeSheet {
        serde_json::from_str(
            r#"{"teach_id":"t1","course_code":"TIF101","course_name":"Basis Data","course_credit":3.0,"academic_year":"2024 / 1",
            "class_locked":false,"total_weight":100.0,
            "evaluations":[{"id":"e1","name":"Tugas","weight":40.0,"thread":1},{"id":"e2","name":"UAS","weight":60.0,"thread":2}],
            "scale":[{"id":"gA","alphabet_code":"A","name":"Istimewa","grade":4.0,"minimum":80.0,"maximum":100.0},
                     {"id":"gB","alphabet_code":"B","name":"Baik","grade":3.0,"minimum":70.0,"maximum":79.99},
                     {"id":"gC","alphabet_code":"","name":"Cukup","grade":2.0,"minimum":60.0,"maximum":69.99}],
            "rows":[{"detail_activity_id":"d1","student_code":"001","student_name":"Sample","is_lock":false,
                     "marks":[{"evaluation_id":"e1","mark":80.0},{"evaluation_id":"e2","mark":90.0}],"mark":86.0,"grade_id":"gA"},
                    {"detail_activity_id":"d2","is_lock":true,"marks":[],"mark":0.0,"grade_id":null}]}"#,
        )
        .unwrap()
    }

    #[test]
    fn previews_follow_the_server_rules() {
        let s = sheet();
        let marks = |a: f64, b: f64| HashMap::from([("e1".to_owned(), a), ("e2".to_owned(), b)]);
        assert_eq!(s.preview_mark(&marks(80.0, 90.0)), 86.0);
        assert_eq!(s.preview_mark(&marks(150.0, -3.0)), 40.0, "held to 0..100");
        assert_eq!(s.preview_grade(79.995).map(Grade::letter), Some("B"));
        assert_eq!(s.preview_grade(10.0).map(Grade::letter), Some("Cukup"), "below the scale, and a blank code reads the name");
        assert_eq!(s.grade(s.rows[0].grade_id.as_deref()).map(Grade::letter), Some("A"));
        assert_eq!((s.rows[0].mark_of("e2"), s.rows[1].mark_of("e2")), (90.0, 0.0));
        assert!(s.weights_valid() && !s.finalised());
    }

    #[test]
    fn typed_marks_are_read_carefully() {
        assert_eq!(parse_mark(""), Some(0.0));
        assert_eq!(parse_mark(" 85,5 "), Some(85.5));
        assert_eq!((parse_mark("101"), parse_mark("-1"), parse_mark("abc"), parse_mark("NaN")), (None, None, None, None));
        assert_eq!((mark_text(80.0), mark_text(85.5)), ("80".to_owned(), "85.5".to_owned()));
        let row = RowInput { detail_activity_id: "d1".into(), marks: vec![ComponentMark { evaluation_id: "e1".into(), mark: 80.0 }] };
        assert_eq!(serde_json::to_value(&row).unwrap(), serde_json::json!({"detail_activity_id":"d1","marks":[{"evaluation_id":"e1","mark":80.0}]}));
    }
}
