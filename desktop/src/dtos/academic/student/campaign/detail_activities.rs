//! One course of a semester, from the server's `DetailActivityResponse`. The fallbacks follow
//! `buildEnrolled` in `web_app/src/lib/enrollment-build.ts`.

use crate::library::i18n::Msg;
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

/// Why a class cannot be taken, worded from the server's block code. An unknown code still reads
/// as unavailable.
pub fn block_message(code: &str) -> Msg {
    match code {
        "LOCKED" => Msg::SemesterLocked,
        "CLASS_LOCKED" => Msg::ClassIsLocked,
        "ALREADY_ENROLLED" => Msg::AlreadyTaken,
        "DUPLICATE_COURSE" => Msg::CourseAlreadyTaken,
        "FULL" => Msg::ClassFull,
        "CREDIT_LIMIT" => Msg::CreditLimit,
        _ => Msg::NotAvailable,
    }
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct Offering {
    pub teach_id: String,
    pub course_id: String,
    #[serde(default)]
    pub course_code: String,
    #[serde(default)]
    pub course_name: String,
    #[serde(default)]
    pub credits: f64,
    #[serde(default)]
    pub class_name: Option<String>,
    #[serde(default)]
    pub lecturers: Vec<String>,
    #[serde(default)]
    pub schedules: Vec<String>,
    #[serde(default)]
    pub enrolled_count: u64,
    #[serde(default)]
    pub max_member: Option<i32>,
    #[serde(default)]
    pub block: Option<String>,
}

impl Offering {
    /// "taken/maximum", or only the number taken when there is no maximum.
    pub fn seats(&self) -> String {
        match self.max_member {
            Some(max) => format!("{}/{max}", self.enrolled_count),
            None => self.enrolled_count.to_string(),
        }
    }
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct Offerings {
    pub locked: bool,
    pub max_credits: f64,
    pub credits_taken: f64,
    #[serde(default)]
    pub offerings: Vec<Offering>,
}

/// What a live seat count did to the list
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SeatUpdate {
    /// Not a class on the list
    Unknown,
    Updated,
    /// A full class has a free seat again. Another reason may now apply, so the list must be read again;
    /// until then the class still reads full.
    Recheck,
}

impl Offerings {
    /// Applies a live seat count. A class that fills up reads full at once; nothing else is decided here.
    pub fn seat_changed(&mut self, teach_id: &str, enrolled: u64, max: Option<i32>) -> SeatUpdate {
        let Some(offering) = self.offerings.iter_mut().find(|o| o.teach_id == teach_id) else { return SeatUpdate::Unknown };
        offering.enrolled_count = enrolled;
        offering.max_member = max;
        let full = max.is_some_and(|m| enrolled >= m.max(0) as u64);
        match offering.block.as_deref() {
            None if full => offering.block = Some("FULL".to_owned()),
            Some("FULL") if !full => return SeatUpdate::Recheck,
            _ => {}
        }
        SeatUpdate::Updated
    }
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

    #[test]
    fn parses_offerings_and_words_the_reasons() {
        let body = r#"{"activity_id":"a1","locked":false,"max_credits":24.0,"credits_taken":3.0,"offerings":[
            {"teach_id":"t1","course_id":"c1","course_code":"MK1","course_name":"Sample","credits":3.0,"class_name":"A",
             "lecturers":["01 - One"],"schedules":["07:00-09:00 · R1"],"enrolled_count":5,"max_member":40,"block":null},
            {"teach_id":"t2","course_id":"c2","class_name":null,"enrolled_count":2,"max_member":null,"block":"FULL"}
        ]}"#;
        let parsed: Offerings = serde_json::from_str(body).unwrap();
        assert_eq!((parsed.credits_taken, parsed.max_credits, parsed.locked), (3.0, 24.0, false));
        assert_eq!((parsed.offerings[0].seats(), parsed.offerings[1].seats()), ("5/40".to_owned(), "2".to_owned()));
        assert!(parsed.offerings[0].block.is_none());
        assert_eq!(block_message(parsed.offerings[1].block.as_deref().unwrap()), Msg::ClassFull);
        assert_eq!(block_message("SOMETHING_NEW"), Msg::NotAvailable);
    }

    #[test]
    fn live_seat_counts_fill_a_class_but_never_free_one() {
        let body = r#"{"locked":false,"max_credits":24.0,"credits_taken":0.0,"offerings":[
            {"teach_id":"open","course_id":"c1","enrolled_count":1,"max_member":2,"block":null},
            {"teach_id":"full","course_id":"c2","enrolled_count":2,"max_member":2,"block":"FULL"},
            {"teach_id":"limit","course_id":"c3","enrolled_count":0,"max_member":2,"block":"CREDIT_LIMIT"}
        ]}"#;
        let mut list: Offerings = serde_json::from_str(body).unwrap();
        let block = |list: &Offerings, i: usize| list.offerings[i].block.clone();

        assert_eq!(list.seat_changed("open", 2, Some(2)), SeatUpdate::Updated);
        assert_eq!((list.offerings[0].seats(), block(&list, 0)), ("2/2".to_owned(), Some("FULL".to_owned())));
        assert_eq!(list.seat_changed("full", 1, Some(2)), SeatUpdate::Recheck);
        assert_eq!((list.offerings[1].seats(), block(&list, 1)), ("1/2".to_owned(), Some("FULL".to_owned())));
        assert_eq!(list.seat_changed("limit", 1, None), SeatUpdate::Updated);
        assert_eq!((list.offerings[2].seats(), block(&list, 2)), ("1".to_owned(), Some("CREDIT_LIMIT".to_owned())));
        assert_eq!(list.seat_changed("elsewhere", 5, None), SeatUpdate::Unknown);
    }
}
