use axum::{
    extract::Request,
    http::{HeaderName, HeaderValue},
    middleware::Next,
    response::Response,
};
use tokio::time::Instant;
use tracing::{Instrument, info, info_span};
use uuid::Uuid;

use crate::error::ApiError;

/// Custom HTTP header used to trace a single request across services and logs.
pub const REQUEST_ID_HEADER: &str = "vws-request-id";
/// Maximum allowed length for a client-supplied request ID before generating a new one.
const MAX_REQUEST_ID_LEN: usize = 128;

/// Logs incoming requests with latency, status code, and a correlation request ID.
pub async fn log_request(mut req: Request, next: Next) -> Result<Response, ApiError> {
    let method = req.method().clone();
    let uri = req.uri().clone();
    let request_id = resolve_request_id(&mut req)?;

    let span = info_span!(
        "http_request",
        request_id = %request_id,
        method = %method,
        uri = %uri,
    );

    let start = Instant::now();
    let mut response = next.run(req).instrument(span.clone()).await;
    let latency_ms = start.elapsed().as_secs_f64() * 1000.0;

    if let Ok(header_val) = HeaderValue::from_str(&request_id) {
        response
            .headers_mut()
            .insert(HeaderName::from_static(REQUEST_ID_HEADER), header_val);
    }

    let _enter = span.enter();
    info!(
        status = response.status().as_u16(),
        latency_ms = format_args!("{latency_ms:.2}"),
        "request completed"
    );

    Ok(response)
}

/// Extracts a valid client request ID or generates and attaches a new `UUIDv4` header.
fn resolve_request_id(req: &mut Request) -> Result<String, ApiError> {
    if let Some(header_val) = req.headers().get(REQUEST_ID_HEADER) {
        let candidate = header_val.to_str().unwrap_or_default().trim();
        let valid_chars = !candidate.is_empty()
            && candidate.len() <= MAX_REQUEST_ID_LEN
            && candidate
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'));

        if valid_chars {
            return Ok(candidate.to_string());
        }
    }

    let generated = Uuid::new_v4().to_string();
    let header_val = HeaderValue::from_str(&generated)
        .map_err(|_| ApiError::InternalError("failed to build request ID header".to_string()))?;

    req.headers_mut().insert(REQUEST_ID_HEADER, header_val);
    Ok(generated)
}
