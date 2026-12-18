//! The HTTP surface: /api/* routes, and the bundle on every other path.

use std::sync::Arc;

use axum::{routing::get, Json, Router};
use serde_json::{json, Value};
use tower_http::trace::{DefaultMakeSpan, DefaultOnResponse, TraceLayer};
use tracing::Level;

use crate::config::Config;

pub type AppState = Arc<Config>;

pub fn router(cfg: AppState) -> Router {
    // One INFO line per /api request: method, path, status, latency. Added
    // before the static fallback, so serving the bundle stays quiet.
    let api = Router::new()
        .route("/api/health", get(health))
        .with_state(cfg.clone())
        .layer(
            TraceLayer::new_for_http()
                .make_span_with(DefaultMakeSpan::new().level(Level::INFO))
                .on_response(DefaultOnResponse::new().level(Level::INFO)),
        );

    match &cfg.static_dir {
        // fallback_service, not nest("/"): a single-page app needs every
        // unknown path to get index.html so the client router can take it.
        Some(dir) => api.fallback_service(
            tower_http::services::ServeDir::new(dir)
                .fallback(tower_http::services::ServeFile::new(dir.join("index.html"))),
        ),
        None => api,
    }
}

/// Mirrored by `Health` in frontend/fro/src/api/mod.rs - change the two
/// together.
async fn health() -> Json<Value> {
    Json(json!({
        "status": "ok",
        "version": env!("CARGO_PKG_VERSION"),
        // systemd sets INVOCATION_ID for every unit it starts, so this tells
        // the installed service apart from a `just run` in a shell.
        "systemd": std::env::var_os("INVOCATION_ID").is_some(),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::{Request, StatusCode};
    use http_body_util::BodyExt;
    use tower::ServiceExt;

    #[tokio::test]
    async fn health_answers_ok() {
        let cfg = Arc::new(Config {
            listen: "127.0.0.1:0".parse().unwrap(),
            static_dir: None,
        });
        let res = router(cfg)
            .oneshot(Request::get("/api/health").body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        let body = res.into_body().collect().await.unwrap().to_bytes();
        let v: Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(v["status"], "ok");
    }
}
