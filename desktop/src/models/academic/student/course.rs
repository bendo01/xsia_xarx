//! One course of a semester, from the server's `DetailActivityResponse`. The fallbacks follow
//! `buildEnrolled` in `web_app/src/lib/enrollment-build.ts`.

use serde::Deserialize;

/// Placeholder text some imported records carry instead of a lecturer's name
const PLACEHOLDER_NAME: &str = "DosenAktifitasPengajaran";

#[derive(Debug, Clone, Default, Deserialize)]
pub struct CourseRef {
    #[serde(default)]
    pub code: Option<String>,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub total_credit: Option<f64>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct GradeRef {
    #[serde(default)]
    pub alphabet_code: Option<String>,
    #[serde(default)]
    pub name: Option<String>,
    /// Grade point
    #[serde(default)]
    pub grade: Option<f64>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct LecturerRef {
    #[serde(default)]
    pub code: Option<String>,
    #[serde(default)]
    pub name: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct CourseRow {
    /// The row on the study plan; needed to drop the course
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub activity_id: String,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub mark: Option<f64>,
    #[serde(default)]
    pub credit: Option<f64>,
    #[serde(default)]
    pub is_lock: Option<bool>,
    #[serde(default)]
    pub course: Option<CourseRef>,
    #[serde(default)]
    pub grade: Option<GradeRef>,
    #[serde(default)]
    pub teach_lecturers: Option<Vec<LecturerRef>>,
}

/// The first value that is present and not blank
fn filled<'a>(values: impl IntoIterator<Item = Option<&'a String>>) -> Option<&'a str> {
    values.into_iter().flatten().map(|v| v.trim()).find(|v| !v.is_empty())
}

impl CourseRow {
    pub fn code(&self) -> &str {
        filled([self.course.as_ref().and_then(|c| c.code.as_ref())]).unwrap_or("-")
    }

    pub fn title(&self) -> &str {
        filled([self.course.as_ref().and_then(|c| c.name.as_ref()), self.name.as_ref()]).unwrap_or("-")
    }

    pub fn credits(&self) -> f64 {
        self.credit.or_else(|| self.course.as_ref().and_then(|c| c.total_credit)).unwrap_or(0.0)
    }

    pub fn grade_letter(&self) -> &str {
        let grade = self.grade.as_ref();
        filled([grade.and_then(|g| g.alphabet_code.as_ref()), grade.and_then(|g| g.name.as_ref())]).unwrap_or("-")
    }

    pub fn grade_point(&self) -> Option<f64> {
        self.grade.as_ref().and_then(|g| g.grade)
    }

    /// "code - name" of every lecturer, one per entry.
    pub fn lecturers(&self) -> Vec<String> {
        self.teach_lecturers
            .iter()
            .flatten()
            .filter_map(|l| {
                let code = filled([l.code.as_ref()]);
                let name = filled([l.name.as_ref()]).filter(|n| !n.starts_with(PLACEHOLDER_NAME));
                match (code, name) {
                    (Some(code), Some(name)) => Some(format!("{code} - {name}")),
                    (code, name) => name.or(code).map(str::to_owned),
                }
            })
            .collect()
    }
}

pub fn total_credits(courses: &[CourseRow]) -> f64 {
    courses.iter().map(CourseRow::credits).sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rows() -> Vec<CourseRow> {
        serde_json::from_str(
            r#"[
            {"activity_id":"a1","name":"Own name","mark":80.5,"credit":null,"is_lock":true,
             "course":{"code":"MK1","name":"Sample Course","total_credit":3.0},
             "grade":{"alphabet_code":"A","name":"Istimewa","grade":4.0},
             "teach_lecturers":[{"code":"01","name":"One"},{"code":"02","name":"DosenAktifitasPengajaran x"},{"code":null,"name":"Three"},{"code":" ","name":""}]},
            {"activity_id":"a1","name":"Fallback","credit":2.0,"course":null,"grade":{"alphabet_code":"","name":"B","grade":null},"teach_lecturers":null}
        ]"#,
        )
        .unwrap()
    }

    #[test]
    fn fallbacks_follow_web_app() {
        let rows = rows();
        let (full, bare) = (&rows[0], &rows[1]);
        assert_eq!((full.code(), full.title(), full.credits(), full.grade_letter(), full.grade_point()), ("MK1", "Sample Course", 3.0, "A", Some(4.0)));
        assert_eq!(full.lecturers(), ["01 - One", "02", "Three"]);
        assert_eq!((bare.code(), bare.title(), bare.credits(), bare.grade_letter(), bare.grade_point()), ("-", "Fallback", 2.0, "B", None));
        assert!(bare.lecturers().is_empty());
        assert_eq!(total_credits(&rows), 5.0);
        assert_eq!(total_credits(&[]), 0.0);
    }
}
