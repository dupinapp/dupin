use std::collections::BTreeMap;

use dupin_extension_http as http;
use dupin_host_services::effects::{Effect, Handler};
use serde::Deserialize;
use serde_json::{Value, json};

use super::{Op, bounded};
use crate::services::Failure;

const MAX_URL_BYTES: usize = 8 * 1024;
const MAX_HEADERS: usize = 64;
const MAX_HEADER_BYTES: usize = 8 * 1024;
const MAX_BODY_BYTES: usize = 1024 * 1024;
const MAX_RESPONSE_BYTES: usize = 2 * 1024 * 1024;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Fetch {
    url: String,
    #[serde(default = "get")]
    method: String,
    #[serde(default)]
    headers: BTreeMap<String, String>,
    body: Option<String>,
}

fn get() -> String {
    "GET".into()
}

pub(super) struct FetchRequest(pub(super) http::Request);

impl Effect for FetchRequest {
    type Output = Result<http::Response, Failure>;
}

pub(super) fn call(host: &impl Handler<FetchRequest>, op: &Op<'_>) -> Result<Value, Failure> {
    let args: Fetch = match op.method {
        "fetch" => op.decode()?,
        _ => return Err(op.unknown()),
    };
    bounded(&args.url, "url", MAX_URL_BYTES)?;
    let method = match args.method.to_ascii_uppercase().as_str() {
        "GET" => http::Method::Get,
        "HEAD" => http::Method::Head,
        "POST" => http::Method::Post,
        "PUT" => http::Method::Put,
        "PATCH" => http::Method::Patch,
        "DELETE" => http::Method::Delete,
        _ => {
            return Err(Failure::invalid(format!(
                "`{}` isn't a supported method",
                args.method
            )));
        }
    };
    if args.headers.len() > MAX_HEADERS {
        return Err(Failure::invalid(format!("at most {MAX_HEADERS} headers")));
    }
    let header_bytes: usize = args
        .headers
        .iter()
        .map(|(name, value)| name.len() + value.len())
        .sum();
    if header_bytes > MAX_HEADER_BYTES {
        return Err(Failure::invalid(format!(
            "headers are at most {MAX_HEADER_BYTES} bytes"
        )));
    }
    if let Some(body) = &args.body {
        bounded(body, "body", MAX_BODY_BYTES)?;
    }
    let request = http::Request {
        method,
        url: args.url,
        headers: args.headers.into_iter().collect(),
        body: args.body.map(String::into_bytes),
    };
    let response = host.handle(FetchRequest(request))?;
    let truncated = response.body.len() > MAX_RESPONSE_BYTES;
    let mut body = response.body;
    body.truncate(MAX_RESPONSE_BYTES);
    let body = body.trim_prefix(b"\xef\xbb\xbf");
    let headers: BTreeMap<_, _> = response.headers.into_iter().collect();
    Ok(json!({
        "status": response.status,
        "url": response.url,
        "redirected": response.redirected,
        "headers": headers,
        "body": String::from_utf8_lossy(body),
        "truncated": truncated,
    }))
}
