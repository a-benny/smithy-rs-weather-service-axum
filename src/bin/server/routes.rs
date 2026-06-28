use axum::{
    body::Body,
    http::{header, Request, Response, StatusCode},
    routing::get,
    Router,
};
use bytes::Bytes;
use http_body_util::{combinators::UnsyncBoxBody, BodyExt, Full};
use std::{
    convert::Infallible,
    future::Future,
    pin::Pin,
    sync::Arc,
    task::{Context as TaskContext, Poll},
};
use tower::{util::BoxCloneSyncService, Service, ServiceExt};
use weather_server::server::body::{to_boxed, BoxBody};

use crate::weather;

type SmithyRequestBody = UnsyncBoxBody<Bytes, Infallible>;

pub fn router() -> Router {
    Router::new()
        .route("/health", get(|| async { "ok" }))
        .fallback_service(smithy_service(weather::service()))
}

fn smithy_service<S>(
    service: S,
) -> BoxCloneSyncService<Request<Body>, Response<BoxBody>, Infallible>
where
    S: Service<Request<SmithyRequestBody>, Response = Response<BoxBody>, Error = Infallible>
        + Clone
        + Send
        + 'static,
    S::Future: Send + 'static,
{
    BoxCloneSyncService::new(AxumSmithyService {
        inner: Arc::new(tokio::sync::Mutex::new(service)),
    })
}

#[derive(Clone)]
struct AxumSmithyService<S> {
    inner: Arc<tokio::sync::Mutex<S>>,
}

impl<S> Service<Request<Body>> for AxumSmithyService<S>
where
    S: Service<Request<SmithyRequestBody>, Response = Response<BoxBody>, Error = Infallible>
        + Clone
        + Send
        + 'static,
    S::Future: Send + 'static,
{
    type Response = Response<BoxBody>;
    type Error = Infallible;
    type Future = Pin<Box<dyn Future<Output = Result<Self::Response, Self::Error>> + Send>>;

    fn poll_ready(&mut self, cx: &mut TaskContext<'_>) -> Poll<Result<(), Self::Error>> {
        let _ = cx;
        Poll::Ready(Ok(()))
    }

    fn call(&mut self, req: Request<Body>) -> Self::Future {
        let inner = self.inner.clone();
        Box::pin(async move {
            let (parts, body) = req.into_parts();
            let Ok(body) = body
                .collect()
                .await
                .map(|body| Full::new(body.to_bytes()).boxed_unsync())
            else {
                return Ok(error_response(StatusCode::BAD_REQUEST));
            };
            let service = inner.lock().await.clone();
            service.oneshot(Request::from_parts(parts, body)).await
        })
    }
}

fn error_response(status: StatusCode) -> Response<BoxBody> {
    Response::builder()
        .status(status)
        .header(header::CONTENT_TYPE, "application/json")
        .body(to_boxed(format!(
            r#"{{"error":"{}"}}"#,
            status.canonical_reason().unwrap_or("error")
        )))
        .expect("valid error response")
}
