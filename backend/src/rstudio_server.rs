//! RStudio Server run as the person using the app, for systems where the
//! desktop app cannot be installed (NixOS: its Electron is marked insecure
//! and never prebuilt). `rserver` from nixpkgs#rstudio-server runs fine
//! without root and without the NixOS service, given its own data folder.
//!
//! It listens on 127.0.0.1 only and skips its login page (`--auth-none`),
//! which is safe only because nothing off this machine can reach it. Keep
//! the address fixed: never make it a setting.

use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::Duration;

/// Loopback only - see the module comment.
const ADDR: &str = "127.0.0.1";
/// RStudio Server's usual port.
pub const PORT: u16 = 8787;

/// Unix sockets live in the data folder, and a socket path may be at most
/// 108 bytes; rserver adds up to about 40 of its own. A longer folder fails
/// with "File name too long", so it is refused up front instead.
const MAX_DATA_DIR: usize = 64;

/// Where the browser opens it.
pub fn url() -> String {
    format!("http://{ADDR}:{PORT}/")
}

/// Whether something already answers on the port.
pub async fn running() -> bool {
    tokio::time::timeout(
        Duration::from_millis(300),
        tokio::net::TcpStream::connect((ADDR, PORT)),
    )
    .await
    .is_ok_and(|r| r.is_ok())
}

/// `$XDG_DATA_HOME/r/rstudio-server`, else `~/.local/share/r/rstudio-server`.
fn data_dir() -> Option<PathBuf> {
    let base = std::env::var_os("XDG_DATA_HOME")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")))?;
    Some(base.join("r").join("rstudio-server"))
}

/// The arguments for `rserver`, given its data folder, the user it runs
/// as, and the R it starts sessions with.
fn args(dir: &Path, user: &str, r: Option<&Path>) -> Vec<String> {
    let d = |name: &str| dir.join(name).display().to_string();
    let mut v = vec![
        format!("--www-address={ADDR}"),
        format!("--www-port={PORT}"),
        format!("--server-user={user}"),
        "--auth-none=1".into(),
        "--server-daemonize=0".into(),
        format!("--server-data-dir={}", d("data")),
        format!("--server-pid-file={}", d("rserver.pid")),
        format!("--database-config-file={}", d("database.conf")),
        format!("--secure-cookie-key-file={}", d("secure-cookie-key")),
    ];
    if let Some(r) = r {
        v.push(format!("--rsession-which-r={}", r.display()));
    }
    v
}

/// Start `rserver` unless it already runs, and wait until it answers.
/// `r` is the R it starts sessions with (None: its own search).
pub async fn start(rserver: &Path, r: Option<&Path>) -> Result<(), String> {
    if running().await {
        return Ok(());
    }
    let dir = data_dir().ok_or("no home folder to keep RStudio Server's files in")?;
    if dir.as_os_str().len() > MAX_DATA_DIR {
        return Err(format!(
            "the folder for RStudio Server's files is too long a path: {}",
            dir.display()
        ));
    }
    let user = std::env::var("USER")
        .or_else(|_| std::env::var("LOGNAME"))
        .map_err(|_| "cannot tell which user to run RStudio Server as")?;
    std::fs::create_dir_all(dir.join("data"))
        .and_then(|_| std::fs::create_dir_all(dir.join("db")))
        .and_then(|_| {
            std::fs::write(
                dir.join("database.conf"),
                format!("provider=sqlite\ndirectory={}\n", dir.join("db").display()),
            )
        })
        .map_err(|e| format!("cannot set up {}: {e}", dir.display()))?;

    let mut cmd = tokio::process::Command::new(rserver);
    cmd.args(args(&dir, &user, r))
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    // Its own process group, so Ctrl+C on `just run` leaves it running.
    #[cfg(unix)]
    cmd.process_group(0);
    let mut child = cmd
        .spawn()
        .map_err(|e| format!("could not start RStudio Server: {e}"))?;
    tracing::info!(path = %rserver.display(), url = %url(), "starting RStudio Server");

    // Up within a few seconds; give it ten. Stop waiting if it exits.
    for _ in 0..50 {
        if running().await {
            tokio::spawn(async move {
                let _ = child.wait().await;
            });
            return Ok(());
        }
        if let Ok(Some(status)) = child.try_wait() {
            return Err(format!(
                "RStudio Server stopped right away ({status}); `journalctl -t rserver` says why"
            ));
        }
        tokio::time::sleep(Duration::from_millis(200)).await;
    }
    let _ = child.kill().await;
    Err("RStudio Server did not answer within 10 seconds".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn listens_on_loopback_only() {
        let a = args(Path::new("/d"), "u", None);
        assert!(a.contains(&"--www-address=127.0.0.1".to_string()));
        assert!(url().starts_with("http://127.0.0.1:"));
    }

    #[test]
    fn passes_r_when_known() {
        let a = args(Path::new("/d"), "u", Some(Path::new("/bin/R")));
        assert!(a.contains(&"--rsession-which-r=/bin/R".to_string()));
        assert!(a.contains(&"--server-user=u".to_string()));
    }
}
