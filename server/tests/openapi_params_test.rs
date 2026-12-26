use std::io::{self, Write};
use std::sync::{Arc, Mutex};

use salvo::Router;
use salvo::oapi::{OpenApi, ParameterIn};
use tracing_subscriber::fmt::MakeWriter;
use xsia_xarx::controllers;

#[derive(Clone, Default)]
struct BufWriter(Arc<Mutex<Vec<u8>>>);

impl Write for BufWriter {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(buf);
        Ok(buf.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl<'a> MakeWriter<'a> for BufWriter {
    type Writer = Self;

    fn make_writer(&'a self) -> Self::Writer {
        self.clone()
    }
}

fn extract_path_params(path: &str) -> Vec<&str> {
    let mut params = Vec::new();
    let mut rest = path;
    while let Some(start) = rest.find('{') {
        let after = &rest[start + 1..];
        let Some(end) = after.find('}') else { break };
        let name = &after[..end];
        if !name.is_empty() && !name.starts_with('*') {
            params.push(name);
        }
        rest = &after[end + 1..];
    }
    params
}

#[test]
fn openapi_documents_all_path_parameters_without_warnings() {
    let buf = BufWriter::default();
    let subscriber = tracing_subscriber::fmt()
        .with_writer(buf.clone())
        .with_ansi(false)
        .with_max_level(tracing::Level::WARN)
        .finish();

    let api_router = Router::with_path("api/v1").append(&mut controllers::api_routers());
    let doc = tracing::subscriber::with_default(subscriber, || {
        OpenApi::new("API", "1.0.0").merge_router(&api_router)
    });

    let logs = String::from_utf8(buf.0.lock().unwrap().clone()).unwrap();
    let param_warnings: Vec<&str> = logs
        .lines()
        .filter(|line| line.contains("parameters information not provided"))
        .collect();

    let mut missing = Vec::new();
    for (path, item) in &doc.paths.0 {
        let expected = extract_path_params(path);
        if expected.is_empty() {
            continue;
        }
        for (method, op) in &item.operations {
            for name in &expected {
                let present = op
                    .parameters
                    .0
                    .iter()
                    .any(|p| p.name == *name && p.parameter_in == ParameterIn::Path);
                if !present {
                    missing.push(format!("{method:?} {path} missing {{{name}}}"));
                }
            }
        }
    }

    assert!(
        param_warnings.is_empty() && missing.is_empty(),
        "Found {} salvo_oapi warnings and {} missing OpenAPI path params.\nWarnings:\n{}\nMissing:\n{}",
        param_warnings.len(),
        missing.len(),
        param_warnings.join("\n"),
        missing.join("\n"),
    );
}
