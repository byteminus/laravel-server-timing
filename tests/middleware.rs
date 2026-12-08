use axum::body::Body;
use axum::{routing::get, Router};
use http::{Request, StatusCode};
use laravel_server_timing::ServerTimingLayer;
use tower::ServiceExt;

#[tokio::test]
async fn reports_duration_and_keeps_existing_timing_on_an_error_response() {
    let router = Router::new()
        .route(
            "/",
            get(|| async {
                (
                    StatusCode::BAD_REQUEST,
                    [("server-timing", "db;dur=2")],
                    "error response",
                )
            }),
        )
        .layer(ServerTimingLayer);

    let response = router.oneshot(Request::new(Body::empty())).await.unwrap();
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    let values: Vec<_> = response
        .headers()
        .get_all("server-timing")
        .iter()
        .map(|value| value.to_str().unwrap())
        .collect();
    assert_eq!(values.len(), 2);
    assert_eq!(values[0], "db;dur=2");
    let duration = values[1].strip_prefix("app;dur=").unwrap();
    let (whole, fraction) = duration.split_once('.').unwrap();
    assert!(whole.bytes().all(|value| value.is_ascii_digit()));
    assert_eq!(fraction.len(), 3);
    assert!(fraction.bytes().all(|value| value.is_ascii_digit()));
}
