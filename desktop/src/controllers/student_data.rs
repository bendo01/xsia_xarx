//! Data sources of the student screens. All read-only; each runs on the background executor.

use crate::controllers::list::{Cursor, ListError};
use crate::models::academic::student::{Adviser, CourseRow, SemesterActivity, Student, pick_student};
use crate::models::common::Page;
use crate::services::api::{ApiClient, ApiError};
use std::sync::OnceLock;

const PAGE_SIZE: &str = "20";
const STUDENTS: &str = "academic/student/master/students";

/// A person's own identities, whatever the server's filter returns.
fn own(students: &mut Vec<Student>, individual_id: &str) {
    students.retain(|s| s.individual_id.as_deref().is_none_or(|id| id == individual_id));
}

/// The identity to show: the one behind the active role (`preferred_id`), otherwise the first.
pub fn identity(api: &ApiClient, individual_id: &str, preferred_id: Option<&str>) -> Result<Option<Student>, ApiError> {
    let mut students: Page<Student> = api.get(STUDENTS, &[("individual_id", individual_id), ("page_size", "50")])?;
    own(&mut students.data, individual_id);
    Ok(pick_student(&students.data, preferred_id).cloned())
}

/// Semesters of the signed-in student, in the server's order.
pub fn activities(
    individual_id: Option<String>,
    preferred_id: Option<String>,
) -> impl Fn(&ApiClient, &Cursor) -> Result<Page<SemesterActivity>, ListError> + Send + Sync {
    let resolved: OnceLock<Option<String>> = OnceLock::new();
    move |api, cursor| {
        let student_id = match resolved.get() {
            Some(id) => id.clone(),
            None => {
                let found = match &individual_id {
                    Some(individual_id) => identity(api, individual_id, preferred_id.as_deref())?.map(|s| s.id),
                    None => None,
                };
                resolved.get_or_init(|| found).clone()
            }
        };
        let Some(student_id) = student_id else { return Ok(Page::single(Vec::new())) };
        let page = cursor.page.to_string();
        let query = [("student_id", student_id.as_str()), ("page", page.as_str()), ("page_size", PAGE_SIZE)];
        Ok(api.get("academic/student/campaign/student-activities", &query)?)
    }
}

/// The courses of one semester.
pub fn courses(activity_id: String) -> impl Fn(&ApiClient, &Cursor) -> Result<Page<CourseRow>, ListError> + Send + Sync {
    move |api, _| {
        let query = [("activity_id", activity_id.as_str()), ("page_size", "100")];
        let page: Page<CourseRow> = api.get("academic/student/campaign/detail-activities", &query)?;
        Ok(Page::single(page.data.into_iter().filter(|c| c.activity_id == activity_id).collect()))
    }
}

/// Academic advisers; the server limits them to the active student.
pub fn advisers() -> impl Fn(&ApiClient, &Cursor) -> Result<Page<Adviser>, ListError> + Send + Sync {
    |api, cursor| {
        let page = cursor.page.to_string();
        Ok(api.get("academic/student/adviser/counsellors", &[("page", page.as_str()), ("page_size", PAGE_SIZE)])?)
    }
}

/// The person's admitted student records.
pub fn admitted(individual_id: Option<String>) -> impl Fn(&ApiClient, &Cursor) -> Result<Page<Student>, ListError> + Send + Sync {
    move |api, cursor| {
        let Some(individual_id) = individual_id.as_deref() else { return Ok(Page::single(Vec::new())) };
        let page = cursor.page.to_string();
        let mut query = vec![("individual_id", individual_id), ("page", page.as_str()), ("page_size", PAGE_SIZE)];
        if !cursor.search.is_empty() {
            query.push(("search", cursor.search.as_str()));
        }
        let mut result: Page<Student> = api.get(STUDENTS, &query)?;
        own(&mut result.data, individual_id);
        Ok(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::services::stub::serve;

    fn page(items: &str) -> &'static str {
        Box::leak(format!(r#"{{"data":[{items}],"total":1,"page":1,"page_size":20,"total_pages":1}}"#).into_boxed_str())
    }

    #[test]
    fn activities_resolve_the_student_once_then_page_through() {
        let students = page(r#"{"id":"s1","individual_id":"i1"},{"id":"s2","individual_id":"i1"}"#);
        let (base, server) = serve(&[("200 OK", students), ("200 OK", page(r#"{"id":"a1"}"#)), ("200 OK", page(""))]);
        let api = ApiClient::with_base(base);
        let fetch = activities(Some("i1".into()), Some("s2".into()));
        assert_eq!(fetch(&api, &Cursor::default()).unwrap().data.len(), 1);
        fetch(&api, &Cursor { page: 2, ..Default::default() }).unwrap();
        let requests = server.join().unwrap();
        assert!(requests[0].starts_with("GET /api/v1/academic/student/master/students?individual_id=i1&"), "{}", requests[0]);
        assert!(requests[1].contains("student-activities?student_id=s2&page=1&page_size=20"), "{}", requests[1]);
        assert!(requests[2].contains("student-activities?student_id=s2&page=2&"), "{}", requests[2]);
    }

    #[test]
    fn a_person_without_a_student_record_gets_an_empty_list() {
        let api = ApiClient::with_base("http://127.0.0.1:1".into());
        assert!(activities(None, None)(&api, &Cursor::default()).unwrap().data.is_empty());
        assert!(admitted(None)(&api, &Cursor::default()).unwrap().data.is_empty());
    }

    #[test]
    fn courses_of_another_semester_are_dropped() {
        let (base, server) = serve(&[("200 OK", page(r#"{"activity_id":"a1"},{"activity_id":"other"}"#))]);
        let result = courses("a1".into())(&ApiClient::with_base(base), &Cursor::default()).unwrap();
        assert!(server.join().unwrap()[0].contains("detail-activities?activity_id=a1&page_size=100"));
        assert_eq!((result.data.len(), result.total, result.total_pages), (1, 1, 1));
    }

    #[test]
    fn admitted_students_are_searched_and_limited_to_the_person() {
        let (base, server) = serve(&[("200 OK", page(r#"{"id":"s1","individual_id":"i1"},{"id":"s9","individual_id":"i9"}"#))]);
        let cursor = Cursor::default().searching("ani");
        let result = admitted(Some("i1".into()))(&ApiClient::with_base(base), &cursor).unwrap();
        assert!(server.join().unwrap()[0].contains("individual_id=i1&page=1&page_size=20&search=ani"));
        assert_eq!(result.data.iter().map(|s| s.id.as_str()).collect::<Vec<_>>(), ["s1"]);
    }
}
