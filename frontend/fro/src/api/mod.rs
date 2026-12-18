//! Fetch helpers for every backend endpoint. Components never call reqwest
//! themselves: one module knows the paths and the response shapes.
use serde::Deserialize;

pub mod install;

/// Absolute URL for a backend path, against the page's own origin.
///
/// reqwest on wasm rejects a relative URL ("builder error"). The backend
/// serves this bundle, and under `dx serve` Dioxus.toml proxies /api, so
/// the page origin is the right base in both cases.
pub fn api_url(path: &str) -> String {
    let origin = web_sys::window()
        .and_then(|w| w.location().origin().ok())
        .unwrap_or_default();
    format!("{origin}{path}")
}

/// GET /api/health. Every field is `Option`, so a drifting backend degrades
/// to a blank cell rather than a failed parse. Mirrors the backend's json!
/// in backend/src/api/mod.rs - change the two together.
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Health {
    pub status: Option<String>,
    pub version: Option<String>,
    /// True when the backend answering is the one systemd started.
    pub systemd: Option<bool>,
}

pub async fn health() -> Result<Health, String> {
    get_json("/api/health").await
}

/// GET /api/rstudio. Mirrors the backend's json! in
/// backend/src/api/mod.rs - change the two together.
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Rstudio {
    pub installed: Option<bool>,
    pub path: Option<String>,
    /// "desktop" (its own window) or "server" (RStudio Server, opened in
    /// the browser at `url`).
    pub kind: Option<String>,
    pub url: Option<String>,
}

pub async fn rstudio() -> Result<Rstudio, String> {
    get_json("/api/rstudio").await
}

/// POST /api/rstudio/start's answer.
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Started {
    pub started: Option<bool>,
    pub error: Option<String>,
    /// Set for RStudio Server: where to open it.
    pub url: Option<String>,
}

/// Ask the backend to start RStudio. Ok carries the address to open for
/// RStudio Server, None for the desktop app (it opens its own window).
/// Err when it did not start, with the backend's reason when it gave one.
pub async fn start_rstudio() -> Result<Option<String>, String> {
    let res = reqwest::Client::new()
        .post(api_url("/api/rstudio/start"))
        // JSON, not a form: the backend requires it (see rstudio_start).
        .header(reqwest::header::CONTENT_TYPE, "application/json")
        .body("{}")
        .send()
        .await
        .map_err(|e| format!("backend not reachable: {e}"))?;
    let status = res.status();
    match res.json::<Started>().await {
        Ok(Started {
            started: Some(true),
            url,
            ..
        }) => Ok(url),
        Ok(s) => Err(s
            .error
            .unwrap_or_else(|| format!("RStudio did not start ({status})"))),
        Err(_) => Err(format!(
            "backend not running - /api/rstudio/start answered {status} (is `just run` up on :3400?)"
        )),
    }
}

/// GET a backend path and parse its JSON body, whatever the status - the
/// backend's errors are JSON too.
///
/// A body that is not JSON never came from the backend: under `dx serve` it
/// is the proxy's answer when nothing listens on :3400, and on the deployed
/// page it is index.html from the SPA fallback (an unknown /api path). The
/// content type is checked first so the error names the actual cause.
pub async fn get_json<T: serde::de::DeserializeOwned>(path: &str) -> Result<T, String> {
    let res = reqwest::get(api_url(path))
        .await
        .map_err(|e| format!("backend not reachable: {e}"))?;
    let status = res.status();
    let ctype = res
        .headers()
        .get(reqwest::header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .to_string();
    if !ctype.starts_with("application/json") {
        if ctype.starts_with("text/html") && status.is_success() {
            return Err(format!(
                "{path} is not a backend route (got the web page instead)"
            ));
        }
        let body = res.text().await.unwrap_or_default();
        let body: String = body.trim().chars().take(200).collect();
        return Err(format!(
            "backend not running - {path} answered {status}{}{body} (is `just run` up on :3400?)",
            if body.is_empty() { "" } else { ": " }
        ));
    }
    res.json::<T>()
        .await
        .map_err(|e| format!("{path}: unexpected JSON from the backend: {e}"))
}
