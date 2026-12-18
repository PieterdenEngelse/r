//! The HTTP surface: /api/* routes, and the bundle on every other path.

use std::sync::Arc;

use axum::{
    extract::State,
    http::StatusCode,
    routing::{get, post},
    Json, Router,
};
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
        .route("/api/rstudio", get(rstudio))
        .route("/api/rstudio/start", post(rstudio_start))
        // Installing R and RStudio: backend/src/install.rs.
        .merge(crate::install::routes())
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

/// `bin` as a program to run: a path is taken as is, a bare name is looked
/// up on PATH and in the places installers put programs (install.rs), so
/// a freshly installed RStudio is found even off the service's PATH.
fn find_program(bin: &str) -> Option<std::path::PathBuf> {
    crate::install::find_program(bin)
}

/// Which RStudio this machine has: the desktop app, or RStudio Server's
/// `rserver` (what the NixOS installer puts in place). Desktop first.
enum Kind {
    Desktop(std::path::PathBuf),
    Server(std::path::PathBuf),
}

fn which_rstudio(cfg: &AppState) -> Option<Kind> {
    find_program(&cfg.rstudio_bin)
        .map(Kind::Desktop)
        .or_else(|| find_program(&cfg.rserver_bin).map(Kind::Server))
}

/// GET /api/rstudio: whether RStudio is installed, where, and which kind -
/// "server" opens in the browser at `url`. Mirrored by `Rstudio` in
/// frontend/fro/src/api/mod.rs - change the two together.
async fn rstudio(State(cfg): State<AppState>) -> Json<Value> {
    Json(match which_rstudio(&cfg) {
        Some(Kind::Desktop(p)) => json!({
            "installed": true,
            "kind": "desktop",
            "path": p.display().to_string(),
        }),
        Some(Kind::Server(p)) => json!({
            "installed": true,
            "kind": "server",
            "path": p.display().to_string(),
            "url": crate::rstudio_server::url(),
        }),
        None => json!({ "installed": false }),
    })
}

/// POST /api/rstudio/start: start RStudio on this machine - the desktop
/// app in its own window, or RStudio Server, answering with the `url` the
/// page then opens.
///
/// Takes a JSON body (any, `{}` will do) so a browser on another site
/// cannot trigger it with a plain form post: a JSON request from a foreign
/// origin needs a CORS preflight, which this backend never grants.
/// RStudio runs on its own; the backend only reaps it when it exits.
async fn rstudio_start(
    State(cfg): State<AppState>,
    Json(_): Json<Value>,
) -> (StatusCode, Json<Value>) {
    let path = match which_rstudio(&cfg) {
        None => {
            return (
                StatusCode::NOT_FOUND,
                Json(json!({ "started": false, "error": "RStudio is not installed" })),
            )
        }
        Some(Kind::Server(rserver)) => {
            let r = crate::install::find(crate::install::Program::R, &cfg.rstudio_bin);
            return match crate::rstudio_server::start(&rserver, r.as_deref()).await {
                Ok(()) => (
                    StatusCode::OK,
                    Json(json!({ "started": true, "url": crate::rstudio_server::url() })),
                ),
                Err(e) => {
                    tracing::warn!(error = %e, "could not start RStudio Server");
                    (
                        StatusCode::INTERNAL_SERVER_ERROR,
                        Json(json!({ "started": false, "error": e })),
                    )
                }
            };
        }
        Some(Kind::Desktop(path)) => path,
    };
    let mut cmd = tokio::process::Command::new(&path);
    cmd.stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());
    // Its own process group, so Ctrl+C on `just run` does not take RStudio
    // down with the backend. Unix only; Windows has no such call.
    #[cfg(unix)]
    cmd.process_group(0);
    let spawned = cmd.spawn();
    match spawned {
        Ok(mut child) => {
            tracing::info!(path = %path.display(), "started RStudio");
            tokio::spawn(async move {
                let _ = child.wait().await;
            });
            (StatusCode::OK, Json(json!({ "started": true })))
        }
        Err(e) => {
            tracing::warn!(path = %path.display(), error = %e, "could not start RStudio");
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "started": false, "error": format!("could not start RStudio: {e}") })),
            )
        }
    }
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
            rstudio_bin: "rstudio".into(),
            rserver_bin: "rserver".into(),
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

    fn cfg_without_rstudio() -> AppState {
        Arc::new(Config {
            listen: "127.0.0.1:0".parse().unwrap(),
            static_dir: None,
            rstudio_bin: "/nonexistent/rstudio".into(),
            rserver_bin: "/nonexistent/rserver".into(),
        })
    }

    #[tokio::test]
    async fn rstudio_missing_is_reported() {
        let res = router(cfg_without_rstudio())
            .oneshot(Request::get("/api/rstudio").body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        let body = res.into_body().collect().await.unwrap().to_bytes();
        let v: Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(v["installed"], false);
        assert!(v["path"].is_null());
    }

    /// A plain form post - what a foreign site can send without a CORS
    /// preflight - is refused before anything is started.
    #[tokio::test]
    async fn rstudio_start_needs_json() {
        let res = router(cfg_without_rstudio())
            .oneshot(
                Request::post("/api/rstudio/start")
                    .header("content-type", "application/x-www-form-urlencoded")
                    .body(Body::from("a=1"))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::UNSUPPORTED_MEDIA_TYPE);
    }

    #[tokio::test]
    async fn rstudio_start_missing_is_404() {
        let res = router(cfg_without_rstudio())
            .oneshot(
                Request::post("/api/rstudio/start")
                    .header("content-type", "application/json")
                    .body(Body::from("{}"))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::NOT_FOUND);
        let body = res.into_body().collect().await.unwrap().to_bytes();
        let v: Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(v["started"], false);
    }
}
