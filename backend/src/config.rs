//! Configuration, read once at startup from the settings registry.

use std::net::SocketAddr;
use std::path::PathBuf;

use anyhow::{Context, Result};

use crate::settings;

#[derive(Clone, Debug)]
pub struct Config {
    pub listen: SocketAddr,
    pub static_dir: Option<PathBuf>,
    /// RStudio as configured: a bare name (looked up on PATH) or a path.
    pub rstudio_bin: String,
    /// RStudio Server's program, used when there is no desktop RStudio.
    /// Not a setting: a field so tests can point it at nothing.
    pub rserver_bin: String,
}

impl Config {
    pub fn from_env() -> Result<Self> {
        let listen = settings::var("R_APP_LISTEN").expect("has a default");
        Ok(Self {
            listen: listen
                .parse()
                .with_context(|| format!("R_APP_LISTEN={listen} is not host:port"))?,
            static_dir: settings::var("R_APP_STATIC_DIR")
                .map(PathBuf::from)
                .or_else(bundled_web),
            rstudio_bin: settings::var("R_APP_RSTUDIO_BIN").expect("has a default"),
            rserver_bin: "rserver".into(),
        })
    }
}

/// `web/` beside the running binary (symlinks resolved), where `just deploy`
/// puts the bundle. None when it has no index.html - a `cargo run` from
/// target/ has none, and then the backend serves the API only.
fn bundled_web() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let exe = std::fs::canonicalize(&exe).unwrap_or(exe);
    let web = exe.parent()?.join("web");
    web.join("index.html").is_file().then_some(web)
}
