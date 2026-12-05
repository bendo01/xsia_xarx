//! The live enrollment feed: the API's WebSocket (`realtime/ws`), held on its own thread and turned into the few
//! events the enrollment screen acts on. Follows `web_app/src/lib/realtime-client.ts` and `src/server/realtime.ts`.
//!
//! The feed reconnects by itself. It stops when its [`Feed`] or the event receiver is dropped.

use serde_json::{Value, json};
use std::io::ErrorKind;
use std::net::TcpStream;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};
use tungstenite::stream::MaybeTlsStream;
use tungstenite::{Message, WebSocket};

/// Keep-alive ping; the server drops idle sockets
const PING_EVERY: Duration = Duration::from_secs(25);
/// Wait before connecting again after the socket is lost
const RETRY_AFTER: Duration = Duration::from_secs(3);
/// How long a read waits, so a stop request is noticed
const TICK: Duration = Duration::from_millis(500);

#[derive(Debug, Clone, PartialEq)]
pub enum FeedEvent {
    /// A class's seat count changed
    Seat { teach_id: String, enrolled: u64, max: Option<i32> },
    /// The student's own study plan changed, possibly on another device
    Plan,
    /// A student's attendance in a meeting was marked, by the lecturer, a QR scan or another device
    Attendance { meeting_id: String, student_id: String, attend_type_id: Option<String>, method: Option<String> },
    /// Connected or lost. A connection after a loss means events may have been missed.
    Live(bool),
}

/// One server `message` (`{event, channel, data}`) as a feed event; anything else is ignored.
pub fn parse(raw: &str) -> Option<FeedEvent> {
    let msg: Value = serde_json::from_str(raw).ok()?;
    if msg.get("event").and_then(Value::as_str) != Some("message") {
        return None;
    }
    let channel = msg.get("channel").and_then(Value::as_str)?;
    let data = msg.get("data")?;
    let kind = data.get("type").and_then(Value::as_str);
    if let Some(id) = channel.strip_prefix("teach:") {
        if kind != Some("seat_changed") {
            return None;
        }
        let enrolled = data.get("enrolled_count").and_then(Value::as_u64)?;
        let teach_id = data.get("teach_id").and_then(Value::as_str).unwrap_or(id).to_owned();
        let max = data.get("max_member").and_then(Value::as_i64).and_then(|m| i32::try_from(m).ok());
        return Some(FeedEvent::Seat { teach_id, enrolled, max });
    }
    if let Some(id) = channel.strip_prefix("meeting:") {
        if kind != Some("attendance_changed") {
            return None;
        }
        let text = |key: &str| data.get(key).and_then(Value::as_str).map(str::to_owned);
        return Some(FeedEvent::Attendance {
            meeting_id: text("meeting_id").unwrap_or_else(|| id.to_owned()),
            student_id: text("student_id")?,
            attend_type_id: text("attend_type_id"),
            method: text("method"),
        });
    }
    (channel.starts_with("activity:") && kind == Some("detail_changed")).then_some(FeedEvent::Plan)
}

/// `http://host/api/v1` → `ws://host/api/v1/realtime/ws?token=…`
pub fn ws_url(api_base: &str, token: &str) -> String {
    let base = api_base.trim_end_matches('/');
    let base = match base.split_once("://") {
        Some(("https", rest)) => format!("wss://{rest}"),
        Some((_, rest)) => format!("ws://{rest}"),
        None => format!("ws://{base}"),
    };
    format!("{base}/realtime/ws?token={token}")
}

/// Stops the feed when dropped
pub struct Feed {
    stop: Arc<AtomicBool>,
}

impl Drop for Feed {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

/// Opens the feed for `channels` (`activity:<id>`, `teach:<id>`, `meeting:<id>`).
pub fn open(api_base: &str, token: &str, channels: Vec<String>) -> (Feed, async_channel::Receiver<FeedEvent>) {
    let (tx, rx) = async_channel::unbounded();
    let stop = Arc::new(AtomicBool::new(false));
    let url = ws_url(api_base, token);
    let flag = stop.clone();
    std::thread::spawn(move || run(&url, &channels, &tx, &flag));
    (Feed { stop }, rx)
}

fn stopped(tx: &async_channel::Sender<FeedEvent>, stop: &AtomicBool) -> bool {
    stop.load(Ordering::Relaxed) || tx.is_closed()
}

fn run(url: &str, channels: &[String], tx: &async_channel::Sender<FeedEvent>, stop: &AtomicBool) {
    while !stopped(tx, stop) {
        let was_live = session(url, channels, tx, stop);
        if was_live && tx.send_blocking(FeedEvent::Live(false)).is_err() {
            return;
        }
        let since = Instant::now();
        while since.elapsed() < RETRY_AFTER && !stopped(tx, stop) {
            std::thread::sleep(TICK);
        }
    }
}

fn set_read_timeout(socket: &mut WebSocket<MaybeTlsStream<TcpStream>>) {
    let tcp = match socket.get_mut() {
        MaybeTlsStream::Plain(stream) => stream,
        MaybeTlsStream::Rustls(stream) => &mut stream.sock,
        _ => return,
    };
    let _ = tcp.set_read_timeout(Some(TICK));
}

/// One connection, until it is lost or the feed stops. Returns whether it got as far as being live.
fn session(url: &str, channels: &[String], tx: &async_channel::Sender<FeedEvent>, stop: &AtomicBool) -> bool {
    let Ok((mut socket, _)) = tungstenite::connect(url) else { return false };
    set_read_timeout(&mut socket);
    for channel in channels {
        let subscribe = json!({ "action": "subscribe", "channel": channel }).to_string();
        if socket.send(Message::text(subscribe)).is_err() {
            return false;
        }
    }
    if tx.send_blocking(FeedEvent::Live(true)).is_err() {
        return true;
    }
    let mut pinged = Instant::now();
    while !stopped(tx, stop) {
        if pinged.elapsed() >= PING_EVERY {
            if socket.send(Message::text(r#"{"action":"ping"}"#)).is_err() {
                return true;
            }
            pinged = Instant::now();
        }
        match socket.read() {
            Ok(Message::Text(text)) => {
                if let Some(event) = parse(text.as_str())
                    && tx.send_blocking(event).is_err()
                {
                    break;
                }
            }
            Ok(Message::Close(_)) => return true,
            Ok(_) => {}
            Err(tungstenite::Error::Io(e)) if matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) => {}
            Err(_) => return true,
        }
    }
    let _ = socket.close(None);
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::TcpListener;

    #[test]
    fn reads_seat_and_plan_messages_only() {
        let seat = r#"{"event":"message","channel":"teach:t1","data":{"type":"seat_changed","teach_id":"t1","enrolled_count":7,"max_member":40},"timestamp":"x"}"#;
        assert_eq!(parse(seat), Some(FeedEvent::Seat { teach_id: "t1".into(), enrolled: 7, max: Some(40) }));
        let no_max = r#"{"event":"message","channel":"teach:t2","data":{"type":"seat_changed","enrolled_count":1,"max_member":null}}"#;
        assert_eq!(parse(no_max), Some(FeedEvent::Seat { teach_id: "t2".into(), enrolled: 1, max: None }));
        let plan = r#"{"event":"message","channel":"activity:a1","data":{"type":"detail_changed","action":"created"}}"#;
        assert_eq!(parse(plan), Some(FeedEvent::Plan));
        for other in [
            r#"{"event":"subscribed","channel":"activity:a1","message":"ok"}"#,
            r#"{"event":"echo","text":"PONG"}"#,
            r#"{"event":"error","message":"Not authorized for channel 'teach:t9'"}"#,
            r#"{"event":"message","channel":"meeting:m1","data":{"type":"attendance_changed"}}"#, // no student
            r#"{"event":"message","channel":"meeting:m1","data":{"type":"something_else","student_id":"s1"}}"#,
            r#"{"event":"message","channel":"teach:t1","data":{"type":"seat_changed"}}"#,
            "not json",
        ] {
            assert_eq!(parse(other), None, "{other}");
        }
    }

    #[test]
    fn reads_attendance_marks_of_a_meeting() {
        let marked = r#"{"event":"message","channel":"meeting:m1","data":{"type":"attendance_changed","meeting_id":"m1","student_id":"s1","attend_type_id":"a","method":"qr"}}"#;
        assert_eq!(
            parse(marked),
            Some(FeedEvent::Attendance { meeting_id: "m1".into(), student_id: "s1".into(), attend_type_id: Some("a".into()), method: Some("qr".into()) })
        );
        let bare = r#"{"event":"message","channel":"meeting:m2","data":{"type":"attendance_changed","student_id":"s9"}}"#;
        assert_eq!(parse(bare), Some(FeedEvent::Attendance { meeting_id: "m2".into(), student_id: "s9".into(), attend_type_id: None, method: None }));
    }

    #[test]
    fn websocket_url_follows_the_api_url() {
        assert_eq!(ws_url("http://127.0.0.1:5800/api/v1/", "abc"), "ws://127.0.0.1:5800/api/v1/realtime/ws?token=abc");
        assert_eq!(ws_url("https://example.test/api/v1", "abc"), "wss://example.test/api/v1/realtime/ws?token=abc");
    }

    /// A one-connection WebSocket server: records what the client sends, then sends `replies` and closes.
    #[allow(clippy::result_large_err)] // the handshake callback's error type is tungstenite's
    fn serve(replies: Vec<&'static str>, expected: usize) -> (String, std::thread::JoinHandle<(String, Vec<String>)>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let base = format!("http://{}/api/v1", listener.local_addr().unwrap());
        let handle = std::thread::spawn(move || {
            let (stream, _) = listener.accept().unwrap();
            let mut path = String::new();
            let mut socket = tungstenite::accept_hdr(stream, |req: &tungstenite::handshake::server::Request, res| {
                path = req.uri().to_string();
                Ok(res)
            })
            .unwrap();
            let mut received = Vec::new();
            while received.len() < expected {
                if let Message::Text(text) = socket.read().unwrap() {
                    received.push(text.as_str().to_owned());
                }
            }
            for reply in replies {
                socket.send(Message::text(reply)).unwrap();
            }
            let _ = socket.close(None);
            while socket.read().is_ok() {}
            (path, received)
        });
        (base, handle)
    }

    #[test]
    fn subscribes_then_forwards_events_and_reports_the_loss() {
        let (base, server) = serve(
            vec![
                r#"{"event":"subscribed","channel":"activity:a1","message":"ok"}"#,
                r#"{"event":"message","channel":"teach:t1","data":{"type":"seat_changed","teach_id":"t1","enrolled_count":3,"max_member":3}}"#,
                r#"{"event":"message","channel":"activity:a1","data":{"type":"detail_changed","action":"deleted"}}"#,
            ],
            2,
        );
        let (feed, events) = open(&base, "tok", vec!["activity:a1".into(), "teach:t1".into()]);
        let next = || events.recv_blocking().unwrap();
        assert_eq!(next(), FeedEvent::Live(true));
        assert_eq!(next(), FeedEvent::Seat { teach_id: "t1".into(), enrolled: 3, max: Some(3) });
        assert_eq!(next(), FeedEvent::Plan);
        assert_eq!(next(), FeedEvent::Live(false));
        drop(feed);

        let (path, received) = server.join().unwrap();
        assert_eq!(path, "/api/v1/realtime/ws?token=tok");
        let sent: Vec<Value> = received.iter().map(|r| serde_json::from_str(r).unwrap()).collect();
        assert_eq!(sent, [json!({"action":"subscribe","channel":"activity:a1"}), json!({"action":"subscribe","channel":"teach:t1"})]);
    }
}
