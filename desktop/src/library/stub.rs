//! Test-only HTTP server that answers with canned responses.

use std::io::{Read, Write};
use std::net::TcpListener;
use std::thread::JoinHandle;

/// Whether the headers and the announced body have arrived.
fn complete(request: &[u8]) -> bool {
    let Some(end) = request.windows(4).position(|w| w == b"\r\n\r\n") else { return false };
    let headers = String::from_utf8_lossy(&request[..end]).to_lowercase();
    let length = headers.lines().find_map(|l| l.strip_prefix("content-length:")).and_then(|v| v.trim().parse().ok()).unwrap_or(0);
    request.len() >= end + 4 + length
}

/// Serves `responses` (status line, JSON body) in order, one connection each.
/// Returns the base URL and, once joined, the requests that arrived.
pub fn serve(responses: &[(&'static str, &'static str)]) -> (String, JoinHandle<Vec<String>>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let base = format!("http://{}/api/v1", listener.local_addr().unwrap());
    let responses = responses.to_vec();
    let handle = std::thread::spawn(move || {
        responses
            .into_iter()
            .map(|(status, body)| {
                let (mut stream, _) = listener.accept().unwrap();
                let mut seen = Vec::new();
                let mut buf = [0; 1024];
                // the whole request, body included: closing with unread data resets the connection
                while !complete(&seen) {
                    let n = stream.read(&mut buf).unwrap();
                    if n == 0 {
                        break;
                    }
                    seen.extend_from_slice(&buf[..n]);
                }
                write!(stream, "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len()).unwrap();
                String::from_utf8(seen).unwrap()
            })
            .collect()
    });
    (base, handle)
}
