pub const API_VERSION: &str = "v1-preview";
// This limits handler execution after Hyper has parsed a complete request.
pub const REQUEST_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(5);

#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "snake_case")]
/// Health states in the versioned, loopback-only launcher protocol.
pub enum HealthStatus {
    Ready,
}

#[derive(Clone, Debug, Eq, PartialEq, serde::Deserialize, serde::Serialize)]
/// JSON returned by the stable Foundation health route.
///
/// The route is available only from the loopback-only service listener. Its
/// `api_version` distinguishes future wire changes; callers should ignore unknown
/// response fields. This serialization is a process contract, not a public Rust SDK
/// commitment.
pub struct HealthResponse {
    pub api_version: String,
    pub service_version: String,
    pub status: HealthStatus,
}

async fn health() -> axum::Json<HealthResponse> {
    axum::Json(HealthResponse {
        api_version: API_VERSION.into(),
        service_version: env!("CARGO_PKG_VERSION").into(),
        status: HealthStatus::Ready,
    })
}

/// Builds the HTTP/1 service router for the loopback listener.
///
/// Foundation exposes only the versioned health route. Runtime logs and process
/// errors do not use this response surface and remain on stderr.
pub fn router() -> axum::Router {
    use axum::{BoxError, error_handling::HandleErrorLayer, http::StatusCode};
    use tower::timeout::TimeoutLayer;

    axum::Router::new().route(
        "/nativeinfer/v1/health",
        axum::routing::get(health).layer((
            HandleErrorLayer::new(|_: BoxError| async { StatusCode::REQUEST_TIMEOUT }),
            TimeoutLayer::new(REQUEST_TIMEOUT),
        )),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn health_is_versioned_and_ready() {
        use axum::{body::Body, http::Request};
        use http_body_util::BodyExt as _;
        use tower::ServiceExt as _;

        let response = router()
            .oneshot(
                Request::builder()
                    .uri("/nativeinfer/v1/health")
                    .body(Body::empty())
                    .expect("test request is valid"),
            )
            .await
            .expect("router responds");
        assert_eq!(response.status(), axum::http::StatusCode::OK);
        let bytes = response
            .into_body()
            .collect()
            .await
            .expect("body reads")
            .to_bytes();
        let health: HealthResponse = serde_json::from_slice(&bytes).expect("health is JSON");
        assert_eq!(health.api_version, "v1-preview");
        assert_eq!(health.status, HealthStatus::Ready);
    }
}
