//! Append a Server-Timing metric for response-header latency.

#![forbid(unsafe_code)]

use http::{HeaderValue, Request, Response};
use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll};
use std::time::{Duration, Instant};
use tower_layer::Layer;
use tower_service::Service;

/// Appends the fixed `app` metric when the inner service returns an HTTP response.
///
/// Timing starts when the request is passed to the inner service and stops when
/// its response headers are available.
#[derive(Clone, Copy, Debug, Default)]
pub struct ServerTimingLayer;

impl<S> Layer<S> for ServerTimingLayer {
    type Service = ServerTiming<S>;

    fn layer(&self, inner: S) -> Self::Service {
        ServerTiming { inner }
    }
}

/// The Tower service returned by [`ServerTimingLayer`].
#[derive(Clone, Debug)]
pub struct ServerTiming<S> {
    inner: S,
}

impl<S, RequestBody, ResponseBody> Service<Request<RequestBody>> for ServerTiming<S>
where
    S: Service<Request<RequestBody>, Response = Response<ResponseBody>>,
    S::Future: Send + 'static,
{
    type Response = Response<ResponseBody>;
    type Error = S::Error;
    type Future = Pin<Box<dyn Future<Output = Result<Self::Response, Self::Error>> + Send>>;

    fn poll_ready(&mut self, cx: &mut Context<'_>) -> Poll<Result<(), Self::Error>> {
        self.inner.poll_ready(cx)
    }

    fn call(&mut self, request: Request<RequestBody>) -> Self::Future {
        let started = Instant::now();
        let response = self.inner.call(request);
        Box::pin(async move {
            let mut response = response.await?;
            response
                .headers_mut()
                .append("server-timing", encode(started.elapsed()));
            Ok(response)
        })
    }
}

fn encode(elapsed: Duration) -> HeaderValue {
    const MAX_MICROSECONDS: u128 = 3_600_000_000;
    let micros = elapsed.as_micros().min(MAX_MICROSECONDS);
    let metric = format!("app;dur={}.{:03}", micros / 1_000, micros % 1_000);
    HeaderValue::from_str(&metric).expect("fixed token and ASCII decimal value")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_fractional_milliseconds_without_floating_point() {
        assert_eq!(encode(Duration::from_micros(10_042)), "app;dur=10.042");
        assert_eq!(encode(Duration::ZERO), "app;dur=0.000");
    }

    #[test]
    fn clamps_to_one_hour() {
        assert_eq!(encode(Duration::from_secs(9_000)), "app;dur=3600000.000");
    }
}
