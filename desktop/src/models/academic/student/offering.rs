//! The classes offered for a semester, from the server's `OfferingsResponse`.

use crate::i18n::Msg;
use serde::Deserialize;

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

#[cfg(test)]
mod tests {
    use super::*;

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
}
