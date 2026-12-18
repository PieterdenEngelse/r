//! GET /api/install and POST /api/install/{program}: installing R and
//! RStudio. Mirrors the json! in backend/src/install.rs - change the two
//! together. Every field `Option`, so drift degrades to a blank, not a
//! failed parse.
use super::{api_url, get_json};
use serde::Deserialize;

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct InstallStatus {
    pub os: Option<String>,
    pub os_name: Option<String>,
    #[serde(default)]
    pub programs: Vec<Program>,
    pub job: Option<Job>,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Program {
    pub id: Option<String>,
    pub name: Option<String>,
    pub installed: Option<bool>,
    pub path: Option<String>,
    pub plan: Option<Plan>,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Plan {
    /// "auto" (the app installs it) or "manual" (a page to install from).
    pub kind: Option<String>,
    pub command: Option<String>,
    /// True when the person is asked for their password.
    pub admin: Option<bool>,
    /// Shown before the button when installing accepts a risk.
    pub warning: Option<String>,
    /// Offered after the plan's script failed.
    pub fallback: Option<Fallback>,
    pub url: Option<String>,
    /// The link's text: what the page is.
    pub label: Option<String>,
    pub why: Option<String>,
}

/// The second way, offered after the first one failed (NixOS RStudio:
/// compile it when no prebuilt copy exists).
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Fallback {
    pub command: Option<String>,
    pub button: Option<String>,
    pub warning: Option<String>,
    pub why: Option<String>,
    pub url: Option<String>,
    pub label: Option<String>,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Job {
    pub program: Option<String>,
    /// "running", "done" or "failed".
    pub state: Option<String>,
    pub exit_code: Option<i32>,
    #[serde(default)]
    pub log: Vec<String>,
}

pub async fn status() -> Result<InstallStatus, String> {
    get_json("/api/install").await
}

#[derive(Deserialize)]
struct Started {
    started: Option<bool>,
    error: Option<String>,
}

/// Start installing `program` ("r" or "rstudio"); `compile` takes the
/// plan's fallback instead.
pub async fn start(program: &str, compile: bool) -> Result<(), String> {
    let path = if compile {
        format!("/api/install/{program}?compile=1")
    } else {
        format!("/api/install/{program}")
    };
    let res = reqwest::Client::new()
        .post(api_url(&path))
        // JSON, not a form: the backend requires it.
        .header(reqwest::header::CONTENT_TYPE, "application/json")
        .body("{}")
        .send()
        .await
        .map_err(|e| format!("backend not reachable: {e}"))?;
    let status = res.status();
    match res.json::<Started>().await {
        Ok(Started {
            started: Some(true),
            ..
        }) => Ok(()),
        Ok(s) => Err(s
            .error
            .unwrap_or_else(|| format!("the install did not start ({status})"))),
        Err(_) => Err(format!(
            "backend not running - {path} answered {status} (is `just run` up on :3400?)"
        )),
    }
}
