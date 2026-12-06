//! Attendance of one class through `teach-meetings`: the meetings, a meeting's roster, saving marks and the rotating
//! QR code. While a meeting is open a live feed (`meeting:{id}`) brings in marks made elsewhere, such as QR scans.
//! The server decides who may mark and refuses locked classes; every save is followed by a read of the roster.

use crate::config::api_base_url;
use crate::controllers::AppController;
use crate::dtos::academic::campaign::transaction::attendance::{Meeting, QrToken, Roster, SaveEntry, changes, first_meeting};
use crate::library::i18n::{Lang, Msg};
use crate::services::api::{ApiClient, ApiError};
use crate::services::realtime::{self, Feed, FeedEvent};
use gpui::{AppContext, Context, Entity, Task};
use serde_json::{Value, json};
use std::collections::HashMap;
use std::time::Duration;

/// How long a QR session stays open, as on the web page
const QR_MINUTES: i64 = 15;
/// Several events in a row cause one read
const RELOAD_DELAY: Duration = Duration::from_millis(300);

const ROOT: &str = "academic/campaign/transaction";

#[derive(Debug, Clone)]
pub enum Action {
    /// The meetings of the class, and whether it is locked
    Meetings,
    /// The roster of a meeting; `true` keeps the marks typed but not saved
    Roster(String, bool),
    Save(String, Vec<SaveEntry>),
    OpenQr(String),
    /// The QR of a meeting whose session is already open
    ShowQr(String),
    CloseQr(String),
}

impl Action {
    fn failure(&self) -> Msg {
        match self {
            Self::Meetings | Self::Roster(..) => Msg::LoadFailed,
            Self::Save(..) => Msg::SaveAttendanceFailed,
            Self::OpenQr(_) | Self::ShowQr(_) | Self::CloseQr(_) => Msg::QrFailed,
        }
    }
}

enum Outcome {
    Meetings { meetings: Vec<Meeting>, locked: bool },
    Roster(Roster),
    Qr(QrToken),
    QrClosed,
}

/// The attendance sheet of a class as PDF: blank to fill by hand, or filled with the marks so far
pub fn print_endpoint(teach_id: &str, filled: bool) -> String {
    format!("{ROOT}/teach-attendance-print/{teach_id}?filled={filled}")
}

fn meeting_path(meeting_id: &str, tail: &str) -> String {
    format!("{ROOT}/teach-meetings/{meeting_id}/{tail}")
}

/// Blocking: runs on the background executor.
fn perform(api: &ApiClient, teach_id: &str, action: &Action) -> Result<Outcome, ApiError> {
    match action {
        Action::Meetings => {
            let meetings = api.get(&format!("{ROOT}/teach-meetings"), &[("teach_id", teach_id)])?;
            // a class that cannot be read counts as open; the server refuses the change anyway
            let locked = api
                .get::<Value>(&format!("{ROOT}/teaches/{teach_id}"), &[])
                .map(|v| v.get("data").unwrap_or(&v).get("is_lock").and_then(Value::as_bool).unwrap_or(false))
                .unwrap_or(false);
            Ok(Outcome::Meetings { meetings, locked })
        }
        Action::Roster(id, _) => api.get(&meeting_path(id, "attendances"), &[]).map(Outcome::Roster),
        Action::Save(id, entries) => {
            let _: Value = api.put_json(&meeting_path(id, "attendances"), &json!({ "entries": entries }))?;
            api.get(&meeting_path(id, "attendances"), &[]).map(Outcome::Roster)
        }
        Action::OpenQr(id) => api.post_json(&meeting_path(id, "qr"), &json!({ "minutes": QR_MINUTES })).map(Outcome::Qr),
        Action::ShowQr(id) => api.get(&meeting_path(id, "qr"), &[]).map(Outcome::Qr),
        Action::CloseQr(id) => api.delete::<Value>(&meeting_path(id, "qr")).map(|_| Outcome::QrClosed),
    }
}

#[derive(Debug, Clone, Default)]
pub struct AttendanceState {
    pub loading: bool,
    /// An action is on its way; no other may start
    pub busy: bool,
    pub meetings: Vec<Meeting>,
    pub locked: bool,
    /// The meeting on screen
    pub active: Option<String>,
    pub roster: Option<Roster>,
    /// Marks chosen but not saved, by student id → attendance type id
    pub edits: HashMap<String, String>,
    /// The meeting whose QR is shown, and its current token
    pub qr: Option<(String, QrToken)>,
    /// Entries sent by the last save
    pub saved: Option<usize>,
    pub failed: Option<(Msg, ApiError)>,
    /// The live feed is connected
    pub live: bool,
}

impl AttendanceState {
    pub fn failure_text(&self, lang: Lang) -> Option<String> {
        self.failed.as_ref().map(|(what, error)| format!("{} {}", what.text(lang), error.text(lang)))
    }

    /// The entries a save would send
    pub fn unsaved(&self) -> Vec<SaveEntry> {
        self.roster.as_ref().map(|r| changes(r, &self.edits)).unwrap_or_default()
    }

    pub fn active_meeting(&self) -> Option<&Meeting> {
        let id = self.active.as_deref()?;
        self.meetings.iter().find(|m| m.id == id)
    }

    /// The QR token of the meeting on screen
    pub fn active_qr(&self) -> Option<&QrToken> {
        self.qr.as_ref().filter(|(id, _)| Some(id) == self.active.as_ref()).map(|(_, token)| token)
    }
}

/// The open feed and the meeting it listens to
struct Live {
    channel: String,
    _feed: Feed,
    _task: Task<()>,
}

pub struct AttendanceController {
    pub state: AttendanceState,
    app: Entity<AppController>,
    teach_id: String,
    task: Option<Task<()>>,
    qr_task: Option<Task<()>>,
    live: Option<Live>,
    /// The feed was lost; the next connection reads the roster again
    gap: bool,
    reload: Option<Task<()>>,
}

impl AttendanceController {
    pub fn new(app: Entity<AppController>, teach_id: String) -> Self {
        Self { state: AttendanceState::default(), app, teach_id, task: None, qr_task: None, live: None, gap: false, reload: None }
    }

    fn token(&self, cx: &Context<Self>) -> Option<String> {
        self.app.read(cx).session.as_ref().map(|s| s.token.clone())
    }

    pub fn load(&mut self, cx: &mut Context<Self>) {
        self.run(Action::Meetings, cx);
    }

    /// Shows another meeting; marks not saved are dropped.
    pub fn select(&mut self, meeting_id: String, cx: &mut Context<Self>) {
        if self.state.busy || self.state.active.as_deref() == Some(meeting_id.as_str()) {
            return;
        }
        self.state.active = Some(meeting_id.clone());
        self.state.roster = None;
        self.state.edits.clear();
        self.state.saved = None;
        self.run(Action::Roster(meeting_id, false), cx);
    }

    /// Chooses a mark for a student; choosing what the server holds undoes the edit.
    pub fn set_mark(&mut self, student_id: &str, attend_type_id: &str, cx: &mut Context<Self>) {
        let held = self.state.roster.as_ref().and_then(|r| r.entries.iter().find(|e| e.student_id == student_id)).and_then(|e| e.attend_type_id.as_deref());
        if held == Some(attend_type_id) {
            self.state.edits.remove(student_id);
        } else {
            self.state.edits.insert(student_id.to_owned(), attend_type_id.to_owned());
        }
        self.state.saved = None;
        cx.notify();
    }

    pub fn mark_all_present(&mut self, cx: &mut Context<Self>) {
        let Some(roster) = &self.state.roster else { return };
        let Some(present) = roster.present_type().map(|t| t.id.clone()) else { return };
        let students: Vec<String> = roster.entries.iter().map(|e| e.student_id.clone()).collect();
        for student in students {
            self.set_mark(&student, &present, cx);
        }
    }

    pub fn save(&mut self, cx: &mut Context<Self>) {
        let (Some(id), entries) = (self.state.active.clone(), self.state.unsaved()) else { return };
        if !entries.is_empty() {
            self.run(Action::Save(id, entries), cx);
        }
    }

    pub fn open_qr(&mut self, cx: &mut Context<Self>) {
        if let Some(id) = self.state.active.clone() {
            self.run(Action::OpenQr(id), cx);
        }
    }

    pub fn show_qr(&mut self, cx: &mut Context<Self>) {
        if let Some(id) = self.state.active.clone() {
            self.run(Action::ShowQr(id), cx);
        }
    }

    pub fn close_qr(&mut self, cx: &mut Context<Self>) {
        if let Some(id) = self.state.active.clone() {
            self.run(Action::CloseQr(id), cx);
        }
    }

    fn run(&mut self, action: Action, cx: &mut Context<Self>) {
        if self.state.busy {
            return;
        }
        let Some(token) = self.token(cx) else { return };
        self.state.busy = true;
        self.state.loading = matches!(action, Action::Meetings);
        self.state.failed = None;
        cx.notify();

        let teach_id = self.teach_id.clone();
        let app = self.app.clone();
        self.task = Some(cx.spawn(async move |this, cx| {
            let (action, result) = cx
                .background_spawn(async move {
                    let api = ApiClient::new().with_token(token);
                    let result = perform(&api, &teach_id, &action);
                    (action, result)
                })
                .await;
            this.update(cx, |this, cx| {
                this.state.busy = false;
                this.state.loading = false;
                match result {
                    Ok(outcome) => this.arrived(&action, outcome, cx),
                    Err(error) if error.is_unauthorized() => app.update(cx, |app, cx| app.sign_out(cx)),
                    Err(error) => {
                        // a locked class answers 409 to anything that changes it
                        if error.status == Some(409) && matches!(action, Action::Save(..) | Action::OpenQr(_)) {
                            this.state.locked = true;
                        }
                        this.state.failed = Some((action.failure(), error));
                    }
                }
                cx.notify();
            })
            .ok();
        }));
    }

    fn arrived(&mut self, action: &Action, outcome: Outcome, cx: &mut Context<Self>) {
        match outcome {
            Outcome::Meetings { meetings, locked } => {
                self.state.locked = locked;
                let keep = self.state.active.as_ref().filter(|id| meetings.iter().any(|m| &m.id == *id)).cloned();
                self.state.active = keep.or_else(|| first_meeting(&meetings).map(|m| m.id.clone()));
                self.state.meetings = meetings;
                if let Some(id) = self.state.active.clone() {
                    self.run(Action::Roster(id, false), cx);
                }
            }
            Outcome::Roster(roster) => {
                let keep_edits = matches!(action, Action::Roster(_, true));
                if !keep_edits {
                    self.state.edits.clear();
                }
                // a mark that now matches the server needs no edit
                self.state.edits.retain(|student, chosen| roster.entries.iter().any(|e| &e.student_id == student && e.attend_type_id.as_ref() != Some(chosen)));
                self.state.roster = Some(roster);
                if let Action::Save(_, entries) = action {
                    self.state.saved = Some(entries.len());
                }
                self.follow(cx);
            }
            Outcome::Qr(token) => {
                if let Action::OpenQr(id) | Action::ShowQr(id) = action {
                    self.set_qr_open(id, true);
                    self.rotate_qr(id.clone(), token, cx);
                }
            }
            Outcome::QrClosed => {
                if let Action::CloseQr(id) = action {
                    self.set_qr_open(id, false);
                    self.state.qr = None;
                    self.qr_task = None;
                }
            }
        }
    }

    fn set_qr_open(&mut self, meeting_id: &str, open: bool) {
        if let Some(meeting) = self.state.meetings.iter_mut().find(|m| m.id == meeting_id) {
            meeting.is_qr_open = open;
        }
    }

    /// Shows `token` and asks for the next one when it runs out, until the session closes or the screen goes away.
    fn rotate_qr(&mut self, meeting_id: String, token: QrToken, cx: &mut Context<Self>) {
        let mut wait = token.expires_in;
        self.state.qr = Some((meeting_id.clone(), token));
        self.qr_task = Some(cx.spawn(async move |this, cx| {
            loop {
                // just after the server rotates; the previous token stays valid for a few seconds
                cx.background_executor().timer(Duration::from_secs(wait.max(1) as u64 + 1)).await;
                let Ok(Some(token)) = this.update(cx, |this, cx| this.token(cx)) else { break };
                let (id, teach_id) = (meeting_id.clone(), String::new());
                let result = cx
                    .background_spawn(async move { perform(&ApiClient::new().with_token(token), &teach_id, &Action::ShowQr(id)) })
                    .await;
                let next = this
                    .update(cx, |this, cx| {
                        let next = match result {
                            Ok(Outcome::Qr(token)) => {
                                let expires = token.expires_in;
                                this.state.qr = Some((meeting_id.clone(), token));
                                Some(expires)
                            }
                            Err(error) if error.is_unauthorized() => {
                                this.app.update(cx, |app, cx| app.sign_out(cx));
                                None
                            }
                            // closed or expired: the session is over
                            _ => {
                                this.state.qr = None;
                                this.set_qr_open(&meeting_id, false);
                                None
                            }
                        };
                        cx.notify();
                        next
                    })
                    .ok()
                    .flatten();
                match next {
                    Some(expires) => wait = expires,
                    None => break,
                }
            }
        }));
    }

    /// Listens to the meeting on screen, reopening the feed when it changed.
    fn follow(&mut self, cx: &mut Context<Self>) {
        let (Some(id), Some(token)) = (self.state.active.clone(), self.token(cx)) else { return };
        let wanted = format!("meeting:{id}");
        if self.live.as_ref().is_some_and(|l| l.channel == wanted) {
            return;
        }
        let (feed, events) = realtime::open(&api_base_url(), &token, vec![wanted.clone()]);
        let task = cx.spawn(async move |this, cx| {
            while let Ok(event) = events.recv().await {
                if this.update(cx, |this, cx| this.on_event(event, cx)).is_err() {
                    break;
                }
            }
        });
        self.state.live = false;
        self.live = Some(Live { channel: wanted, _feed: feed, _task: task });
    }

    fn on_event(&mut self, event: FeedEvent, cx: &mut Context<Self>) {
        match event {
            FeedEvent::Attendance { meeting_id, student_id, attend_type_id, method } => {
                // a mark being typed is not overwritten
                let mine = self.state.active.as_deref() == Some(meeting_id.as_str()) && !self.state.edits.contains_key(&student_id);
                if let (true, Some(roster)) = (mine, &mut self.state.roster) {
                    roster.apply(&student_id, attend_type_id, method);
                    cx.notify();
                }
            }
            FeedEvent::Live(live) => {
                self.state.live = live;
                if !live {
                    self.gap = true;
                } else if std::mem::take(&mut self.gap) {
                    self.reload_soon(cx);
                }
                cx.notify();
            }
            FeedEvent::Seat { .. } | FeedEvent::Plan => {}
        }
    }

    /// Reads the roster again after the feed was lost, keeping what is being typed.
    fn reload_soon(&mut self, cx: &mut Context<Self>) {
        self.reload = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(RELOAD_DELAY).await;
            this.update(cx, |this, cx| {
                if let Some(id) = this.state.active.clone() {
                    this.run(Action::Roster(id, true), cx);
                }
            })
            .ok();
        }));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::library::stub::serve;

    const MEETINGS: &str = r#"[{"id":"m1","sequence":1,"meeting_type":"regular","is_qr_open":false}]"#;
    const ROSTER: &str = r#"{"attend_types":[{"id":"a","alphabet_code":"H","name":"Hadir"}],"entries":[{"student_id":"s1","student_name":"Ani","student_code":"01"}]}"#;

    fn body(request: &str) -> Value {
        serde_json::from_str(request.split("\r\n\r\n").nth(1).unwrap()).unwrap()
    }

    #[test]
    fn meetings_come_with_the_lock_of_the_class() {
        let (base, server) = serve(&[("200 OK", MEETINGS), ("200 OK", r#"{"data":{"is_lock":true}}"#)]);
        let Outcome::Meetings { meetings, locked } = perform(&ApiClient::with_base(base), "t1", &Action::Meetings).unwrap() else { panic!() };
        assert_eq!((meetings.len(), locked), (1, true));
        let requests = server.join().unwrap();
        assert!(requests[0].starts_with("GET /api/v1/academic/campaign/transaction/teach-meetings?teach_id=t1 "), "{}", requests[0]);
        assert!(requests[1].starts_with("GET /api/v1/academic/campaign/transaction/teaches/t1 "), "{}", requests[1]);
    }

    #[test]
    fn an_unreadable_class_counts_as_open() {
        let (base, _server) = serve(&[("200 OK", MEETINGS), ("403 Forbidden", r#"{"message":"no"}"#)]);
        let Outcome::Meetings { locked, .. } = perform(&ApiClient::with_base(base), "t1", &Action::Meetings).unwrap() else { panic!() };
        assert!(!locked);
    }

    #[test]
    fn saving_sends_the_entries_then_reads_the_roster() {
        let (base, server) = serve(&[("200 OK", ROSTER), ("200 OK", r#"{"message":"ok"}"#), ("200 OK", ROSTER)]);
        let api = ApiClient::with_base(base);
        let Outcome::Roster(roster) = perform(&api, "t1", &Action::Roster("m1".into(), false)).unwrap() else { panic!() };
        assert_eq!(roster.entries.len(), 1);
        let entry = SaveEntry { student_id: "s1".into(), attend_type_id: "a".into() };
        assert!(matches!(perform(&api, "t1", &Action::Save("m1".into(), vec![entry])).unwrap(), Outcome::Roster(_)));

        let requests = server.join().unwrap();
        let path = "/api/v1/academic/campaign/transaction/teach-meetings/m1/attendances";
        assert!(requests[0].starts_with(&format!("GET {path} ")), "{}", requests[0]);
        assert!(requests[1].starts_with(&format!("PUT {path} ")), "{}", requests[1]);
        assert_eq!(body(&requests[1]), json!({ "entries": [{ "student_id": "s1", "attend_type_id": "a" }] }));
    }

    #[test]
    fn the_qr_session_opens_rotates_and_closes() {
        let token = r#"{"token":"abc","expires_in":30}"#;
        let (base, server) = serve(&[("200 OK", token), ("200 OK", token), ("200 OK", r#"{"message":"closed"}"#)]);
        let api = ApiClient::with_base(base);
        let Outcome::Qr(opened) = perform(&api, "t1", &Action::OpenQr("m1".into())).unwrap() else { panic!() };
        assert_eq!((opened.token.as_str(), opened.expires_in), ("abc", 30));
        assert!(matches!(perform(&api, "t1", &Action::ShowQr("m1".into())).unwrap(), Outcome::Qr(_)));
        assert!(matches!(perform(&api, "t1", &Action::CloseQr("m1".into())).unwrap(), Outcome::QrClosed));

        let requests = server.join().unwrap();
        let path = "/api/v1/academic/campaign/transaction/teach-meetings/m1/qr";
        assert!(requests[0].starts_with(&format!("POST {path} ")), "{}", requests[0]);
        assert_eq!(body(&requests[0]), json!({ "minutes": 15 }));
        assert!(requests[1].starts_with(&format!("GET {path} ")), "{}", requests[1]);
        assert!(requests[2].starts_with(&format!("DELETE {path} ")), "{}", requests[2]);
    }

    #[test]
    fn the_sheet_is_asked_blank_or_filled() {
        assert_eq!(print_endpoint("t1", false), "academic/campaign/transaction/teach-attendance-print/t1?filled=false");
        assert!(print_endpoint("t1", true).ends_with("/t1?filled=true"));
    }

    #[test]
    fn a_closed_qr_session_is_refused() {
        let (base, _server) = serve(&[("409 Conflict", r#"{"message":"QR is closed"}"#)]);
        let error = perform(&ApiClient::with_base(base), "t1", &Action::ShowQr("m1".into())).err().unwrap();
        assert_eq!(error.status, Some(409));
    }
}
