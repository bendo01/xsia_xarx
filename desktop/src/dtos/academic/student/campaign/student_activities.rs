use serde::Deserialize;

#[derive(Debug, Clone, Default, Deserialize)]
pub struct AcademicYear {
    #[serde(default)]
    pub code: i32,
}

/// One semester of a student, from the server's `StudentActivityResponse`.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct SemesterActivity {
    pub id: String,
    #[serde(default)]
    pub name: Option<String>,
    /// Semester GPA (IPS)
    #[serde(default)]
    pub cumulative_index: f64,
    /// Cumulative GPA (IPK)
    #[serde(default)]
    pub grand_cumulative_index: f64,
    #[serde(default)]
    pub total_credit: Option<f64>,
    #[serde(default)]
    pub grand_total_credit: Option<f64>,
    #[serde(default)]
    pub academic_year: Option<AcademicYear>,
    #[serde(default)]
    pub academic_year_name: Option<String>,
    #[serde(default)]
    pub student_code: Option<String>,
    #[serde(default)]
    pub student_name: Option<String>,
    #[serde(default)]
    pub unit_name: Option<String>,
    #[serde(default)]
    pub status_name: Option<String>,
    /// A locked semester takes no changes
    #[serde(default)]
    pub is_lock: Option<bool>,
}

impl SemesterActivity {
    /// What to call the semester on screen.
    pub fn title(&self) -> &str {
        self.academic_year_name.as_deref().or(self.name.as_deref()).unwrap_or("-")
    }

    /// IPK, falling back to the semester GPA while the cumulative one is not computed yet
    /// (as `ActivityCourses.tsx` does).
    pub fn cumulative_gpa(&self) -> f64 {
        if self.grand_cumulative_index != 0.0 { self.grand_cumulative_index } else { self.cumulative_index }
    }
}

/// Orders by academic year code, newest first; the API orders by creation time, which can differ.
pub fn newest_first(activities: &mut [SemesterActivity]) {
    activities.sort_by_key(|a| std::cmp::Reverse(a.academic_year.as_ref().map_or(i32::MIN, |y| y.code)));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dtos::common::Page;

    #[test]
    fn parses_a_page_and_orders_it_by_academic_year() {
        let body = r#"{"data":[
            {"id":"a1","name":"Draft","cumulative_index":3.5,"grand_cumulative_index":3.4,"total_credit":20.0,
             "grand_total_credit":null,"academic_year":{"id":"y1","code":20231,"name":"2023 Ganjil"},"academic_year_name":"2023 Ganjil"},
            {"id":"a2","cumulative_index":0.0,"grand_cumulative_index":0.0,"academic_year":null},
            {"id":"a3","cumulative_index":3.0,"grand_cumulative_index":3.2,"academic_year":{"code":20241}}
        ],"total":3,"page":1,"page_size":50,"total_pages":1}"#;
        let mut page: Page<SemesterActivity> = serde_json::from_str(body).unwrap();
        newest_first(&mut page.data);
        let ids: Vec<&str> = page.data.iter().map(|a| a.id.as_str()).collect();
        assert_eq!(ids, ["a3", "a1", "a2"]);
        assert_eq!((page.data[1].title(), page.data[1].total_credit), ("2023 Ganjil", Some(20.0)));
        assert_eq!(page.data[2].title(), "-");
        assert_eq!(page.data[1].cumulative_gpa(), 3.4);
        let fresh = SemesterActivity { cumulative_index: 3.1, ..Default::default() };
        assert_eq!(fresh.cumulative_gpa(), 3.1);
    }
}
