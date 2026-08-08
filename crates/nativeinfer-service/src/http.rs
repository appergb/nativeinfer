pub const API_VERSION: &str = "v1-preview";

#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum HealthStatus {
    Ready,
}

#[derive(Clone, Debug, Eq, PartialEq, serde::Deserialize, serde::Serialize)]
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

pub fn router() -> axum::Router {
    axum::Router::new().route("/nativeinfer/v1/health", axum::routing::get(health))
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
