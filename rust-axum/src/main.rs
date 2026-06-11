use std::net::SocketAddr;

use axum::extract::Path;
use axum::http::StatusCode;
use axum::response::IntoResponse;
use axum::routing::get;
use axum::Router;
use axum_prometheus::PrometheusMetricLayer;
use tracing::{error, info, warn};
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .json()
        .with_current_span(false)
        .with_span_list(false)
        .with_target(false)
        .with_env_filter(EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")))
        .init();

    let (prometheus_layer, metric_handle) = PrometheusMetricLayer::pair();

    let app = Router::new()
        .route("/", get(root))
        .route("/users/{id}", get(get_user))
        .route("/boom", get(boom))
        .route("/metrics", get(move || async move { metric_handle.render() }))
        .layer(prometheus_layer);

    let addr = SocketAddr::from(([0, 0, 0, 0], 8080));
    info!(addr = %addr, "axum-demo listening");

    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

async fn root() -> &'static str {
    info!(route = "/", "served root");
    "hello from axum-demo"
}

async fn get_user(Path(id): Path<String>) -> impl IntoResponse {
    info!(user_id = %id, "lookup user");
    format!("user {id}")
}

async fn boom() -> impl IntoResponse {
    error!(reason = "demo", "intentional 500 for metrics demo");
    warn!("boom is about to fire");
    (StatusCode::INTERNAL_SERVER_ERROR, "boom")
}
