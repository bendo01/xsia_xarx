//! The one blocking HTTP client for the backend. Call from a background executor, never the UI thread.

use crate::config::api_base_url;
use crate::library::i18n::{Lang, Msg};
use crate::dtos::auth::{LoginRequest, LoginResponse};
use serde::de::DeserializeOwned;
use serde_json::Value;
use std::time::Duration;

const DOCUMENT_TIMEOUT: Duration = Duration::from_secs(60);
/// Largest document accepted, in bytes
const DOCUMENT_LIMIT: u64 = 20 * 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErrorKind {
    /// The server could not be reached; the detail is the transport error
    Unreachable(String),
    /// The body could not be read as the expected type
    BadResponse(String),
    /// The server answered with an error status
    Rejected,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApiError {
    pub status: Option<u16>,
    pub kind: ErrorKind,
    /// The server's own wording, shown as sent
    pub server_message: Option<String>,
}

impl ApiError {
    pub fn is_unauthorized(&self) -> bool {
        self.status == Some(401)
    }

    pub fn text(&self, lang: Lang) -> String {
        if let Some(message) = &self.server_message {
            return message.clone();
        }
        match &self.kind {
            ErrorKind::Unreachable(detail) => format!("{}: {detail}", Msg::Unreachable.text(lang)),
            ErrorKind::BadResponse(detail) => format!("{}: {detail}", Msg::BadResponse.text(lang)),
            ErrorKind::Rejected => {
                let status = self.status.map_or_else(String::new, |s| format!(" ({s})"));
                format!("{}{status}", Msg::Rejected.text(lang))
            }
        }
    }
}

#[derive(Clone)]
pub struct ApiClient {
    agent: ureq::Agent,
    base: String,
    token: Option<String>,
}

impl Default for ApiClient {
    fn default() -> Self {
        Self::new()
    }
}

impl ApiClient {
    /// A client that sends no token, for signing in.
    pub fn new() -> Self {
        Self::with_base(api_base_url())
    }

    pub(crate) fn with_base(base: String) -> Self {
        let agent = ureq::Agent::config_builder()
            .timeout_global(Some(Duration::from_secs(20)))
            .http_status_as_error(false)
            .build()
            .into();
        Self { agent, base, token: None }
    }

    /// The same client, sending `token` as a bearer token.
    pub fn with_token(mut self, token: impl Into<String>) -> Self {
        self.token = Some(token.into());
        self
    }

    pub fn login(&self, req: &LoginRequest) -> Result<LoginResponse, ApiError> {
        let body = serde_json::json!({ "email": req.email.trim(), "password": req.password });
        let res = self
            .agent
            .post(format!("{}/login", self.base))
            .header("Accept", "application/json")
            .send_json(body);
        read(res)
    }

    /// `GET {base}/{path}?{query}` with the token, parsed as `T`.
    pub fn get<T: DeserializeOwned>(&self, path: &str, query: &[(&str, &str)]) -> Result<T, ApiError> {
        let mut req = self.agent.get(format!("{}/{path}", self.base)).header("Accept", "application/json");
        if let Some(token) = &self.token {
            req = req.header("Authorization", format!("Bearer {token}"));
        }
        for (key, value) in query {
            req = req.query(*key, *value);
        }
        read(req.call())
    }

    /// `GET {base}/{path}` with the token, returning the body as it is (for documents).
    pub fn get_bytes(&self, path: &str) -> Result<Vec<u8>, ApiError> {
        let mut req = self.agent.get(format!("{}/{path}", self.base));
        if let Some(token) = &self.token {
            req = req.header("Authorization", format!("Bearer {token}"));
        }
        // generating a document takes longer than reading a record
        let req = req.config().timeout_global(Some(DOCUMENT_TIMEOUT)).build();
        let mut res = req.call().map_err(unreachable)?;
        let status = res.status().as_u16();
        if !(200..300).contains(&status) {
            let body: Value = res.body_mut().read_json().unwrap_or_default();
            return Err(rejected(status, &body));
        }
        res.body_mut()
            .with_config()
            .limit(DOCUMENT_LIMIT)
            .read_to_vec()
            .map_err(|e| ApiError { status: Some(status), kind: ErrorKind::BadResponse(e.to_string()), server_message: None })
    }

    /// `POST {base}/{path}` with the token and a JSON body.
    pub fn post_json<T: DeserializeOwned>(&self, path: &str, body: &Value) -> Result<T, ApiError> {
        let mut req = self.agent.post(format!("{}/{path}", self.base)).header("Accept", "application/json");
        if let Some(token) = &self.token {
            req = req.header("Authorization", format!("Bearer {token}"));
        }
        read(req.send_json(body))
    }

    /// `PUT {base}/{path}` with the token and a JSON body.
    pub fn put_json<T: DeserializeOwned>(&self, path: &str, body: &Value) -> Result<T, ApiError> {
        let mut req = self.agent.put(format!("{}/{path}", self.base)).header("Accept", "application/json");
        if let Some(token) = &self.token {
            req = req.header("Authorization", format!("Bearer {token}"));
        }
        read(req.send_json(body))
    }

    /// `DELETE {base}/{path}` with the token.
    pub fn delete<T: DeserializeOwned>(&self, path: &str) -> Result<T, ApiError> {
        let mut req = self.agent.delete(format!("{}/{path}", self.base)).header("Accept", "application/json");
        if let Some(token) = &self.token {
            req = req.header("Authorization", format!("Bearer {token}"));
        }
        read(req.call())
    }

    /// `POST {base}/{path}` with the token and no body.
    pub fn post<T: DeserializeOwned>(&self, path: &str) -> Result<T, ApiError> {
        let mut req = self.agent.post(format!("{}/{path}", self.base)).header("Accept", "application/json");
        if let Some(token) = &self.token {
            req = req.header("Authorization", format!("Bearer {token}"));
        }
        read(req.send_empty())
    }
}

fn read<T: DeserializeOwned>(res: Result<ureq::http::Response<ureq::Body>, ureq::Error>) -> Result<T, ApiError> {
    let mut res = res.map_err(unreachable)?;
    let status = res.status().as_u16();
    let body: Value = res.body_mut().read_json().unwrap_or_default();
    if !(200..300).contains(&status) {
        return Err(rejected(status, &body));
    }
    serde_json::from_value(body).map_err(|e| ApiError { status: Some(status), kind: ErrorKind::BadResponse(e.to_string()), server_message: None })
}

fn unreachable(error: ureq::Error) -> ApiError {
    ApiError { status: None, kind: ErrorKind::Unreachable(error.to_string()), server_message: None }
}

fn rejected(status: u16, body: &Value) -> ApiError {
    ApiError { status: Some(status), kind: ErrorKind::Rejected, server_message: error_message(body) }
}

/// Mirrors the web client: message, brief, error.brief, error.message, error.
fn error_message(body: &Value) -> Option<String> {
    let pick = |v: &Value| v.as_str().map(str::to_string);
    pick(&body["message"])
        .or_else(|| pick(&body["brief"]))
        .or_else(|| pick(&body["error"]["brief"]))
        .or_else(|| pick(&body["error"]["message"]))
        .or_else(|| pick(&body["error"]))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::library::stub::serve;

    #[test]
    fn get_sends_the_token_and_the_query() {
        let (base, server) = serve(&[("200 OK", r#"{"n":7}"#)]);
        let value: Value = ApiClient::with_base(base).with_token("tok").get("things", &[("page", "2"), ("q", "a b")]).unwrap();
        let request = server.join().unwrap()[0].to_lowercase();
        assert_eq!(value["n"], 7);
        assert!(request.starts_with("get /api/v1/things?page=2&q=a"), "{request}");
        assert!(request.contains("authorization: bearer tok"), "{request}");
    }

    #[test]
    fn get_bytes_returns_the_body_and_reports_refusals() {
        let (base, server) = serve(&[("200 OK", "%PDF-1.7 body"), ("403 Forbidden", r#"{"message":"Not yours"}"#)]);
        let api = ApiClient::with_base(base).with_token("tok");
        assert_eq!(api.get_bytes("doc/1").unwrap(), b"%PDF-1.7 body");
        let error = api.get_bytes("doc/2").unwrap_err();
        let requests = server.join().unwrap();
        assert!(requests[0].to_lowercase().contains("authorization: bearer tok"), "{}", requests[0]);
        assert!(requests[0].starts_with("GET /api/v1/doc/1 "), "{}", requests[0]);
        assert_eq!((error.status, error.server_message.as_deref()), (Some(403), Some("Not yours")));
    }

    #[test]
    fn post_json_and_delete_send_the_token_and_the_method() {
        let (base, server) = serve(&[("200 OK", "{}"), ("409 Conflict", r#"{"error":{"brief":"Class is full"}}"#)]);
        let api = ApiClient::with_base(base).with_token("tok");
        api.post_json::<Value>("things", &serde_json::json!({ "a": 1 })).unwrap();
        let error = api.delete::<Value>("things/7").unwrap_err();
        let requests = server.join().unwrap();
        assert!(requests[0].starts_with("POST /api/v1/things "), "{}", requests[0]);
        assert!(requests[0].to_lowercase().contains("content-type: application/json"), "{}", requests[0]);
        assert!(requests[1].starts_with("DELETE /api/v1/things/7 "), "{}", requests[1]);
        assert!(requests.iter().all(|r| r.to_lowercase().contains("authorization: bearer tok")));
        assert_eq!(error.server_message.as_deref(), Some("Class is full"));
    }

    #[test]
    fn post_sends_the_token() {
        let (base, server) = serve(&[("200 OK", r#"{}"#)]);
        ApiClient::with_base(base).with_token("tok").post::<Value>("user/set_current_role/r1").unwrap();
        let request = server.join().unwrap()[0].to_lowercase();
        assert!(request.starts_with("post /api/v1/user/set_current_role/r1 "), "{request}");
        assert!(request.contains("authorization: bearer tok"), "{request}");
    }

    #[test]
    fn an_error_status_keeps_the_status_and_the_server_message() {
        let (base, server) = serve(&[("401 Unauthorized", r#"{"error":{"brief":"Token expired"}}"#)]);
        let error = ApiClient::with_base(base).get::<Value>("things", &[]).unwrap_err();
        let request = server.join().unwrap()[0].to_lowercase();
        assert!(error.is_unauthorized());
        assert_eq!(error.text(Lang::En), "Token expired");
        assert!(!request.contains("authorization:"), "{request}");
    }

    #[test]
    fn an_error_without_a_message_is_worded_in_the_chosen_language() {
        let error = ApiError { status: Some(500), kind: ErrorKind::Rejected, server_message: None };
        assert_eq!(error.text(Lang::Id), "Permintaan ditolak server (500)");
        assert_eq!(error.text(Lang::En), "The server rejected the request (500)");
    }
}
