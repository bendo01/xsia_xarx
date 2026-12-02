//! A lecturer record, from the server's `LecturerResponse` with the relations its `show` endpoint loads.
//! Shaping follows `shapeLecturer` in `web_app/src/server/lecturer.ts` and `web_app/src/lib/lecturer-teach.ts`.

use serde::Deserialize;
use std::collections::BTreeMap;

/// A study program the lecturer is based in
#[derive(Debug, Clone, Default, Deserialize)]
pub struct Homebase {
    #[serde(default)]
    pub unit_name: Option<String>,
    #[serde(default)]
    pub status_name: Option<String>,
    #[serde(default)]
    pub contract_name: Option<String>,
    #[serde(default)]
    pub created_at: Option<String>,
    #[serde(default)]
    pub updated_at: Option<String>,
}

/// One academic rank or group the lecturer held
#[derive(Debug, Clone, Default, Deserialize)]
pub struct History {
    #[serde(default, alias = "rank_name", alias = "group_name")]
    pub name: Option<String>,
    #[serde(default)]
    pub decree_number: Option<String>,
    #[serde(default)]
    pub decree_date: Option<String>,
    #[serde(default)]
    pub start_date: Option<String>,
    #[serde(default)]
    pub end_date: Option<String>,
    #[serde(default)]
    pub created_at: Option<String>,
}

/// A class the lecturer teaches, from the server's `LecturerAssignedTeachResponse`
#[derive(Debug, Clone, Default, Deserialize)]
pub struct AssignedTeach {
    #[serde(default)]
    pub teach_id: String,
    #[serde(default)]
    pub lecturer_id: String,
    #[serde(default)]
    pub teach_name: Option<String>,
    #[serde(default)]
    pub activity_name: Option<String>,
    #[serde(default)]
    pub course_code: Option<String>,
    #[serde(default)]
    pub course_name: Option<String>,
    #[serde(default)]
    pub class_name: Option<String>,
    #[serde(default)]
    pub class_alphabet_code: Option<String>,
    /// The class belongs to the lecturer's homebase
    #[serde(default)]
    pub is_lecturer_home_base: bool,
    #[serde(default)]
    pub credit: f64,
    #[serde(default)]
    pub course_total_credit: Option<f64>,
    #[serde(default)]
    pub planning: i64,
    #[serde(default)]
    pub realization: i64,
    #[serde(default)]
    pub academic_year_id: Option<String>,
    #[serde(default)]
    pub academic_year_name: Option<String>,
    #[serde(default)]
    pub academic_year_code: Option<i64>,
}

/// Sessions a class plans when it does not say
const DEFAULT_SESSIONS: i64 = 16;

impl AssignedTeach {
    /// The lecturer's own credit for the class, otherwise the course's
    pub fn credits(&self) -> f64 {
        if self.credit != 0.0 { self.credit } else { self.course_total_credit.unwrap_or(0.0) }
    }

    /// The class name, otherwise its letter
    pub fn class_label(&self) -> Option<String> {
        let filled = |v: &Option<String>| v.as_deref().map(str::trim).filter(|v| !v.is_empty()).map(str::to_owned);
        filled(&self.class_name).or_else(|| filled(&self.class_alphabet_code))
    }

    /// Sessions held and planned
    pub fn sessions(&self) -> (i64, i64) {
        (self.realization, if self.planning > 0 { self.planning } else { DEFAULT_SESSIONS })
    }

    /// Sessions held, as a percentage of those planned (0 to 100); 0 when nothing is planned
    pub fn progress(&self) -> i64 {
        if self.planning <= 0 {
            return 0;
        }
        ((self.realization as f64 / self.planning as f64) * 100.0).round().clamp(0.0, 100.0) as i64
    }

    fn matches(&self, query: &str) -> bool {
        [&self.course_name, &self.course_code, &self.class_name, &self.class_alphabet_code, &self.teach_name, &self.activity_name, &self.academic_year_name]
            .into_iter()
            .flatten()
            .any(|v| v.to_lowercase().contains(query))
    }
}

/// An academic year to filter the classes by
#[derive(Debug, Clone, PartialEq)]
pub struct YearOption {
    pub id: String,
    pub name: Option<String>,
    pub code: Option<i64>,
}

/// The academic years of `classes`, latest first. Follows `distinctYears` in `web_app/src/lib/lecturer-teach.ts`.
pub fn distinct_years(classes: &[AssignedTeach]) -> Vec<YearOption> {
    let mut years: Vec<YearOption> = Vec::new();
    for class in classes {
        let Some(id) = class.academic_year_id.as_deref() else { continue };
        if years.iter().all(|y| y.id != id) {
            let name = class.academic_year_name.clone().filter(|n| !n.trim().is_empty());
            years.push(YearOption { id: id.to_owned(), name, code: class.academic_year_code });
        }
    }
    years.sort_by(|a, b| b.code.unwrap_or(0).cmp(&a.code.unwrap_or(0)).then_with(|| a.name.cmp(&b.name)));
    years
}

/// The classes matching `search` (any case, over course, class, activity and year) in `year` (all when `None`),
/// latest year first, then by course name. Follows `filterTeaches` in `web_app/src/lib/lecturer-teach.ts`.
pub fn filter_classes<'a>(classes: &'a [AssignedTeach], search: &str, year: Option<&str>) -> Vec<&'a AssignedTeach> {
    let query = search.trim().to_lowercase();
    let mut found: Vec<&AssignedTeach> = classes
        .iter()
        .filter(|c| query.is_empty() || c.matches(&query))
        .filter(|c| year.is_none_or(|y| c.academic_year_id.as_deref() == Some(y)))
        .collect();
    found.sort_by(|a, b| {
        b.academic_year_code
            .unwrap_or(0)
            .cmp(&a.academic_year_code.unwrap_or(0))
            .then_with(|| b.academic_year_name.cmp(&a.academic_year_name))
            .then_with(|| a.course_name.cmp(&b.course_name))
    });
    found
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct Lecturer {
    pub id: String,
    #[serde(default)]
    pub code: String,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub front_title: Option<String>,
    #[serde(default)]
    pub last_title: Option<String>,
    #[serde(default)]
    pub nuptk: Option<String>,
    #[serde(default)]
    pub unit_name: Option<String>,
    #[serde(default)]
    pub rank_name: Option<String>,
    #[serde(default)]
    pub group_name: Option<String>,
    #[serde(default)]
    pub status_name: Option<String>,
    #[serde(default)]
    pub contract_name: Option<String>,
    #[serde(default, deserialize_with = "list")]
    pub homebases: Vec<Homebase>,
    #[serde(default, deserialize_with = "list")]
    pub academic_ranks: Vec<History>,
    #[serde(default, deserialize_with = "list")]
    pub academic_groups: Vec<History>,
    #[serde(default, deserialize_with = "list")]
    pub assigned_teaches: Vec<AssignedTeach>,
}

/// A missing or `null` relation reads as empty
fn list<'de, D: serde::Deserializer<'de>, T: Deserialize<'de>>(d: D) -> Result<Vec<T>, D::Error> {
    Ok(Option::<Vec<T>>::deserialize(d)?.unwrap_or_default())
}

/// The first of `dates` that is present and not blank
fn first_date<'a>(dates: &[&'a Option<String>]) -> &'a str {
    dates.iter().filter_map(|d| d.as_deref()).map(str::trim).find(|d| !d.is_empty()).unwrap_or("")
}

/// Teaching in one academic year
#[derive(Debug, Clone, PartialEq)]
pub struct YearLoad {
    pub name: Option<String>,
    pub code: Option<i64>,
    pub classes: usize,
    pub credits: f64,
    pub planned: i64,
    pub realized: i64,
}

impl Lecturer {
    /// Puts every history newest first and keeps only the lecturer's own classes. Call once after reading.
    pub fn shaped(mut self) -> Self {
        self.homebases.sort_by(|a, b| first_date(&[&b.updated_at, &b.created_at]).cmp(first_date(&[&a.updated_at, &a.created_at])));
        for history in [&mut self.academic_ranks, &mut self.academic_groups] {
            history.sort_by(|a, b| {
                let key = |h: &History| first_date(&[&h.start_date, &h.decree_date, &h.created_at]).to_owned();
                key(b).cmp(&key(a))
            });
        }
        let id = self.id.clone();
        self.assigned_teaches.retain(|t| t.lecturer_id.is_empty() || t.lecturer_id == id);
        self
    }

    /// The current homebase
    pub fn homebase(&self) -> Option<&Homebase> {
        self.homebases.first()
    }

    pub fn unit(&self) -> Option<&str> {
        self.homebase().and_then(|h| h.unit_name.as_deref()).or(self.unit_name.as_deref())
    }

    pub fn status(&self) -> Option<&str> {
        self.homebase().and_then(|h| h.status_name.as_deref()).or(self.status_name.as_deref())
    }

    pub fn contract(&self) -> Option<&str> {
        self.homebase().and_then(|h| h.contract_name.as_deref()).or(self.contract_name.as_deref())
    }

    pub fn rank(&self) -> Option<&str> {
        self.academic_ranks.first().and_then(|r| r.name.as_deref()).or(self.rank_name.as_deref())
    }

    pub fn group(&self) -> Option<&str> {
        self.academic_groups.first().and_then(|g| g.name.as_deref()).or(self.group_name.as_deref())
    }

    pub fn total_credits(&self) -> f64 {
        // an empty f64 sum is -0.0
        self.assigned_teaches.iter().map(AssignedTeach::credits).sum::<f64>() + 0.0
    }

    /// Classes, credits and sessions per academic year, oldest first. Classes without a year are left out.
    pub fn yearly_load(&self) -> Vec<YearLoad> {
        let mut years: BTreeMap<&str, YearLoad> = BTreeMap::new();
        for teach in &self.assigned_teaches {
            let Some(year) = teach.academic_year_id.as_deref() else { continue };
            let load = years.entry(year).or_insert_with(|| YearLoad {
                name: teach.academic_year_name.clone().filter(|n| !n.trim().is_empty()),
                code: teach.academic_year_code,
                classes: 0,
                credits: 0.0,
                planned: 0,
                realized: 0,
            });
            load.classes += 1;
            load.credits += teach.credits();
            load.planned += teach.planning;
            load.realized += teach.realization;
        }
        let mut loads: Vec<YearLoad> = years.into_values().collect();
        loads.sort_by(|a, b| a.code.unwrap_or(0).cmp(&b.code.unwrap_or(0)).then_with(|| a.name.cmp(&b.name)));
        loads
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lecturer() -> Lecturer {
        serde_json::from_str::<Lecturer>(
            r#"{"id":"l1","code":"0001","name":"Sample","unit_name":"Fallback Unit","rank_name":"Old Rank","group_name":null,"status_name":"Aktif",
            "homebases":[
                {"id":"h1","unit_name":"Older Unit","status_name":"Tetap","contract_name":"PNS","created_at":"2019-01-01T00:00:00","updated_at":null},
                {"id":"h2","unit_name":"Current Unit","status_name":"Tetap","contract_name":"Yayasan","created_at":"2020-01-01T00:00:00","updated_at":"2024-05-01T00:00:00"}],
            "academic_ranks":[
                {"id":"r1","rank_name":"Asisten Ahli","decree_number":"SK-1","start_date":"2015-01-01","end_date":"2019-12-31"},
                {"id":"r2","rank_name":"Lektor","decree_number":"SK-2","start_date":"2020-01-01","end_date":null}],
            "academic_groups":null,
            "assigned_teaches":[
                {"lecturer_id":"l1","credit":3.0,"planning":16,"realization":14,"academic_year_id":"y2","academic_year_name":"2024/2025","academic_year_code":2024},
                {"lecturer_id":"l1","credit":0.0,"course_total_credit":2.0,"planning":16,"realization":16,"academic_year_id":"y1","academic_year_name":"","academic_year_code":2023},
                {"lecturer_id":"l1","credit":2.0,"planning":0,"realization":0,"academic_year_id":"y2","academic_year_name":"2024/2025","academic_year_code":2024},
                {"lecturer_id":"l1","credit":1.0,"planning":0,"realization":0,"academic_year_id":null},
                {"lecturer_id":"someone-else","credit":9.0,"academic_year_id":"y2"}]}"#,
        )
        .unwrap()
        .shaped()
    }

    #[test]
    fn current_records_come_first_with_the_record_as_fallback() {
        let l = lecturer();
        assert_eq!((l.unit(), l.status(), l.contract()), (Some("Current Unit"), Some("Tetap"), Some("Yayasan")));
        assert_eq!((l.rank(), l.group()), (Some("Lektor"), None));
        assert_eq!(l.academic_ranks[1].name.as_deref(), Some("Asisten Ahli"));

        let bare: Lecturer = serde_json::from_str::<Lecturer>(r#"{"id":"l2","unit_name":"Unit","rank_name":"Rank","status_name":"S"}"#).unwrap().shaped();
        assert_eq!((bare.unit(), bare.rank(), bare.status(), bare.contract()), (Some("Unit"), Some("Rank"), Some("S"), None));
        assert!(bare.yearly_load().is_empty());
        assert_eq!(bare.total_credits().to_string(), "0");
    }

    #[test]
    fn classes_are_filtered_by_text_and_year_latest_first() {
        let classes: Vec<AssignedTeach> = serde_json::from_str(
            r#"[
            {"teach_id":"t1","course_code":"TIF101","course_name":"Basis Data","class_name":"A","academic_year_id":"y1","academic_year_name":"2023 / 1","academic_year_code":20231,"planning":16,"realization":8},
            {"teach_id":"t2","course_code":"TIF202","course_name":"Algoritma","class_name":null,"class_alphabet_code":"B","academic_year_id":"y2","academic_year_name":"2024 / 1","academic_year_code":20241,"planning":0,"realization":3},
            {"teach_id":"t3","course_code":"TIF303","course_name":"Jaringan","class_name":"C","academic_year_id":"y2","academic_year_name":"2024 / 1","academic_year_code":20241,"planning":10,"realization":12},
            {"teach_id":"t4","course_name":"Tanpa Tahun"}
        ]"#,
        )
        .unwrap();
        let ids = |found: Vec<&AssignedTeach>| found.iter().map(|c| c.teach_id.clone()).collect::<Vec<_>>();
        assert_eq!(ids(filter_classes(&classes, "", None)), ["t2", "t3", "t1", "t4"]);
        assert_eq!(ids(filter_classes(&classes, "  tif1 ", None)), ["t1"]);
        assert_eq!(ids(filter_classes(&classes, "2024", None)), ["t2", "t3"]);
        assert_eq!(ids(filter_classes(&classes, "", Some("y1"))), ["t1"]);
        assert_eq!(ids(filter_classes(&classes, "jaringan", Some("y1"))), Vec::<String>::new());

        let years = distinct_years(&classes);
        assert_eq!(years.iter().map(|y| y.id.as_str()).collect::<Vec<_>>(), ["y2", "y1"]);

        assert_eq!((classes[0].class_label().as_deref(), classes[1].class_label().as_deref(), classes[3].class_label()), (Some("A"), Some("B"), None));
        assert_eq!((classes[0].sessions(), classes[0].progress()), ((8, 16), 50));
        assert_eq!((classes[1].sessions(), classes[1].progress()), ((3, 16), 0), "nothing planned");
        assert_eq!(classes[2].progress(), 100, "never above 100");
    }

    #[test]
    fn teaching_is_counted_per_year_for_the_lecturer_only() {
        let l = lecturer();
        assert_eq!((l.assigned_teaches.len(), l.total_credits()), (4, 8.0));
        let load = l.yearly_load();
        assert_eq!(load.len(), 2);
        assert_eq!(load[0], YearLoad { name: None, code: Some(2023), classes: 1, credits: 2.0, planned: 16, realized: 16 });
        assert_eq!(load[1], YearLoad { name: Some("2024/2025".into()), code: Some(2024), classes: 2, credits: 5.0, planned: 16, realized: 14 });
    }
}
