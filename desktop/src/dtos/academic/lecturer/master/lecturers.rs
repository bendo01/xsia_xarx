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

/// A class the lecturer teaches
#[derive(Debug, Clone, Default, Deserialize)]
pub struct AssignedTeach {
    #[serde(default)]
    pub lecturer_id: String,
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

impl AssignedTeach {
    /// The lecturer's own credit for the class, otherwise the course's
    pub fn credits(&self) -> f64 {
        if self.credit != 0.0 { self.credit } else { self.course_total_credit.unwrap_or(0.0) }
    }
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
    fn teaching_is_counted_per_year_for_the_lecturer_only() {
        let l = lecturer();
        assert_eq!((l.assigned_teaches.len(), l.total_credits()), (4, 8.0));
        let load = l.yearly_load();
        assert_eq!(load.len(), 2);
        assert_eq!(load[0], YearLoad { name: None, code: Some(2023), classes: 1, credits: 2.0, planned: 16, realized: 16 });
        assert_eq!(load[1], YearLoad { name: Some("2024/2025".into()), code: Some(2024), classes: 2, credits: 5.0, planned: 16, realized: 14 });
    }
}
