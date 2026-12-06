//! The attendance of a class, from the server's `teach-meetings` endpoints: the meetings of a class, one meeting's
//! roster with the attendance types, and the rotating QR token. The server decides who may mark and what is stored.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// The alphabet code of "present"; "mark all present" uses it, as the web page does
pub const PRESENT_CODE: &str = "H";

#[derive(Debug, Clone, Default, Deserialize, PartialEq)]
pub struct Meeting {
    pub id: String,
    #[serde(default)]
    pub sequence: i32,
    /// `regular`, `midterm` or `final`
    #[serde(default)]
    pub meeting_type: String,
    #[serde(default)]
    pub is_qr_open: bool,
}

/// The meeting to show first: one whose QR is open, else the first
pub fn first_meeting(meetings: &[Meeting]) -> Option<&Meeting> {
    meetings.iter().find(|m| m.is_qr_open).or_else(|| meetings.first())
}

#[derive(Debug, Clone, Default, Deserialize, PartialEq)]
pub struct AttendType {
    pub id: String,
    #[serde(default)]
    pub alphabet_code: String,
    #[serde(default)]
    pub name: String,
}

impl AttendType {
    /// The short label of a button: the letter, else the name
    pub fn label(&self) -> &str {
        let code = self.alphabet_code.trim();
        if code.is_empty() { &self.name } else { code }
    }
}

#[derive(Debug, Clone, Default, Deserialize, PartialEq)]
pub struct RosterEntry {
    pub student_id: String,
    #[serde(default)]
    pub student_name: String,
    #[serde(default)]
    pub student_code: String,
    #[serde(default)]
    pub attend_type_id: Option<String>,
    /// `manual` or `qr`
    #[serde(default)]
    pub method: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize, PartialEq)]
pub struct Roster {
    #[serde(default)]
    pub attend_types: Vec<AttendType>,
    #[serde(default)]
    pub entries: Vec<RosterEntry>,
}

impl Roster {
    pub fn present_type(&self) -> Option<&AttendType> {
        self.attend_types.iter().find(|t| t.alphabet_code.trim().eq_ignore_ascii_case(PRESENT_CODE))
    }

    /// A student's mark on the server changed (another device, a QR scan)
    pub fn apply(&mut self, student_id: &str, attend_type_id: Option<String>, method: Option<String>) {
        if let Some(entry) = self.entries.iter_mut().find(|e| e.student_id == student_id) {
            entry.attend_type_id = attend_type_id;
            entry.method = method;
        }
    }
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct SaveEntry {
    pub student_id: String,
    pub attend_type_id: String,
}

/// The entries to send: every edit that differs from what the server holds, in roster order
pub fn changes(roster: &Roster, edits: &HashMap<String, String>) -> Vec<SaveEntry> {
    roster
        .entries
        .iter()
        .filter_map(|e| {
            let chosen = edits.get(&e.student_id)?;
            (e.attend_type_id.as_ref() != Some(chosen)).then(|| SaveEntry { student_id: e.student_id.clone(), attend_type_id: chosen.clone() })
        })
        .collect()
}

/// The token the QR code shows, and the seconds until the server rotates it
#[derive(Debug, Clone, Default, Deserialize, PartialEq)]
pub struct QrToken {
    pub token: String,
    #[serde(default)]
    pub expires_in: i64,
}

/// What a successful scan recorded
#[derive(Debug, Clone, Default, Deserialize, PartialEq)]
pub struct ScanResult {
    #[serde(default)]
    pub sequence: i32,
    #[serde(default)]
    pub attend_type: AttendType,
}

/// What a student pasted, as the token: the code is plain text, so only stray whitespace and line breaks are dropped.
pub fn clean_token(pasted: &str) -> String {
    pasted.split_whitespace().collect()
}

/// The QR modules, row by row, `true` where dark; `None` if the text cannot be encoded
pub fn qr_modules(text: &str) -> Option<Vec<Vec<bool>>> {
    use qrcode::{Color, EcLevel, QrCode};
    let code = QrCode::with_error_correction_level(text.as_bytes(), EcLevel::M).ok()?;
    let width = code.width();
    Some(code.to_colors().chunks(width).map(|row| row.iter().map(|c| *c == Color::Dark).collect()).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn roster() -> Roster {
        serde_json::from_str(
            r#"{"attend_types":[{"id":"a","code":1,"alphabet_code":"H","name":"Hadir"},{"id":"b","code":2,"alphabet_code":"A","name":"Alpa"}],
                "entries":[{"student_id":"s1","student_name":"Ani","student_code":"01","attend_type_id":"a","method":"qr"},
                           {"student_id":"s2","student_name":"Budi","student_code":"02"}]}"#,
        )
        .unwrap()
    }

    #[test]
    fn the_first_meeting_is_the_one_with_open_qr() {
        let meetings: Vec<Meeting> = serde_json::from_str(r#"[{"id":"m1","sequence":1},{"id":"m2","sequence":2,"is_qr_open":true,"meeting_type":"regular"}]"#).unwrap();
        assert_eq!(first_meeting(&meetings).unwrap().id, "m2");
        assert_eq!(first_meeting(&meetings[..1]).unwrap().id, "m1");
        assert!(first_meeting(&[]).is_none());
    }

    #[test]
    fn only_edits_that_differ_are_sent() {
        let roster = roster();
        let edits = HashMap::from([("s1".to_owned(), "a".to_owned()), ("s2".to_owned(), "b".to_owned()), ("gone".to_owned(), "a".to_owned())]);
        assert_eq!(changes(&roster, &edits), [SaveEntry { student_id: "s2".into(), attend_type_id: "b".into() }]);
        assert!(changes(&roster, &HashMap::new()).is_empty());
    }

    #[test]
    fn present_is_found_by_its_letter_and_labels_fall_back_to_the_name() {
        let mut roster = roster();
        assert_eq!(roster.present_type().unwrap().id, "a");
        roster.attend_types[1].alphabet_code = " ".into();
        assert_eq!(roster.attend_types[1].label(), "Alpa");
        assert_eq!(roster.attend_types[0].label(), "H");
    }

    #[test]
    fn a_live_mark_replaces_the_entry() {
        let mut roster = roster();
        roster.apply("s2", Some("b".into()), Some("manual".into()));
        assert_eq!(roster.entries[1].attend_type_id.as_deref(), Some("b"));
        roster.apply("nobody", Some("b".into()), None);
        assert_eq!(roster.entries.len(), 2);
    }

    #[test]
    fn a_pasted_token_loses_stray_whitespace() {
        assert_eq!(clean_token("  ab12\ncd34 \t"), "ab12cd34");
        assert_eq!(clean_token(" \n"), "");
    }

    #[test]
    fn a_scan_result_reads_the_meeting_and_the_mark() {
        let result: ScanResult = serde_json::from_str(r#"{"meeting_id":"m","teach_id":"t","sequence":3,"attend_type":{"id":"a","code":1,"alphabet_code":"H","name":"Hadir"}}"#).unwrap();
        assert_eq!((result.sequence, result.attend_type.label()), (3, "H"));
    }

    #[test]
    fn a_token_becomes_a_square_of_modules() {
        let modules = qr_modules("0123456789abcdef0123456789abcdef").unwrap();
        assert!(modules.len() >= 21 && modules.iter().all(|r| r.len() == modules.len()));
        assert!(modules.iter().flatten().any(|m| *m));
    }
}
