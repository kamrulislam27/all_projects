//! API middleware.

use axum::middleware::from_fn;
use axum::Router;
use axum::extract::Request;
use axum::middleware::Next;
use axum::response::Response;
use uuid::Uuid;

/// Adds a request id to tracing spans and response headers.
pub async fn request_context(req: Request, next: Next) -> Response {
    let request_id = req
        .headers()
        .get("x-request-id")
        .and_then(|v| v.to_str().ok())
        .map(|s| s.to_string())
        .unwrap_or_else(|| Uuid::new_v4().to_string());

    let span = tracing::info_span!("request", request_id = %request_id, path = %req.uri().path());
    let _guard = span.enter();

    let mut response = next.run(req).await;
    if let Ok(value) = request_id.parse() {
        response.headers_mut().insert("x-request-id", value);
    }
    response
}

/// Convenience wrapper to apply request context middleware.
pub fn with_request_context(router: Router) -> Router {
    router.layer(from_fn(request_context))
}