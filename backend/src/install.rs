//! Installing R and RStudio for the person using the app, with the
//! operating system's own package manager.
//!
//! One plan per (OS family, program): a script the app runs itself
//! ("auto"), or a page to install from by hand ("manual") where no package
//! manager can do it (RStudio on Arch and openSUSE). On Linux the script
//! runs as root through pkexec, so the person approves it in their
//! desktop's password dialog; NixOS needs no root (`nix profile`). On
//! Windows winget runs it, and the installers ask for approval themselves.
//!
//! One install at a time. Its progress lives in [`JOB`] and is read by
//! GET /api/install; the page polls it while a job runs.

use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::{Arc, Mutex, OnceLock};

use axum::{
    extract::{Path as UrlPath, Query, State},
    http::StatusCode,
    routing::{get, post},
    Json, Router,
};
use serde_json::{json, Value};
use tokio::io::{AsyncBufReadExt, BufReader};

use crate::api::AppState;

/// The operating system family: which package manager installs R.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Os {
    Windows,
    /// Debian, Ubuntu, Mint and the rest of the apt family.
    Debian,
    Fedora,
    /// RHEL, Rocky, Alma, CentOS: dnf, with R from EPEL.
    Rhel,
    Suse,
    Arch,
    NixOs,
    Other,
}

impl Os {
    pub fn id(self) -> &'static str {
        match self {
            Os::Windows => "windows",
            Os::Debian => "debian",
            Os::Fedora => "fedora",
            Os::Rhel => "rhel",
            Os::Suse => "suse",
            Os::Arch => "arch",
            Os::NixOs => "nixos",
            Os::Other => "other",
        }
    }
}

/// `ID`, `ID_LIKE` and `PRETTY_NAME` from an os-release file.
pub fn parse_os_release(text: &str) -> (String, String, String) {
    let mut id = String::new();
    let mut like = String::new();
    let mut pretty = String::new();
    for line in text.lines() {
        let Some((k, v)) = line.split_once('=') else {
            continue;
        };
        let v = v.trim().trim_matches('"').trim_matches('\'').to_string();
        match k.trim() {
            "ID" => id = v,
            "ID_LIKE" => like = v,
            "PRETTY_NAME" => pretty = v,
            _ => {}
        }
    }
    (id, like, pretty)
}

/// The family for an os-release `ID` and `ID_LIKE`.
pub fn classify(id: &str, like: &str) -> Os {
    let words: Vec<&str> = std::iter::once(id).chain(like.split_whitespace()).collect();
    let has = |w: &str| words.contains(&w);
    if has("nixos") {
        Os::NixOs
    } else if has("fedora") && id == "fedora" {
        Os::Fedora
    } else if has("rhel") || has("centos") || has("rocky") || has("almalinux") {
        Os::Rhel
    } else if has("fedora") {
        Os::Fedora
    } else if has("debian") || has("ubuntu") {
        Os::Debian
    } else if words
        .iter()
        .any(|w| w.starts_with("opensuse") || *w == "suse" || *w == "sles")
    {
        Os::Suse
    } else if has("arch") {
        Os::Arch
    } else {
        Os::Other
    }
}

/// This machine's family and a name to show for it.
pub fn detect() -> (Os, String) {
    if cfg!(windows) {
        return (Os::Windows, "Windows".into());
    }
    let text = std::fs::read_to_string("/etc/os-release")
        .or_else(|_| std::fs::read_to_string("/usr/lib/os-release"))
        .unwrap_or_default();
    let (id, like, pretty) = parse_os_release(&text);
    let name = if pretty.is_empty() {
        std::env::consts::OS.to_string()
    } else {
        pretty
    };
    (classify(&id, &like), name)
}

/// What the app can install.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Program {
    R,
    Rstudio,
}

impl Program {
    pub fn from_id(id: &str) -> Option<Self> {
        match id {
            "r" => Some(Program::R),
            "rstudio" => Some(Program::Rstudio),
            _ => None,
        }
    }
    pub fn id(self) -> &'static str {
        match self {
            Program::R => "r",
            Program::Rstudio => "rstudio",
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Program::R => "R",
            Program::Rstudio => "RStudio",
        }
    }
}

/// Folders searched besides PATH. A user service's PATH is short, and the
/// places a package manager puts programs are not all on it: the per-user
/// and system Nix profiles on NixOS, /usr/lib/rstudio for Posit's packages.
fn extra_dirs() -> Vec<PathBuf> {
    let mut v = Vec::new();
    if cfg!(windows) {
        for var in ["ProgramFiles", "ProgramW6432", "LOCALAPPDATA"] {
            if let Some(base) = std::env::var_os(var) {
                let base = PathBuf::from(base);
                v.push(base.join("RStudio"));
                v.push(base.join("Programs").join("RStudio"));
                // R puts each version in its own folder: R\R-4.5.2\bin.
                if let Ok(rd) = std::fs::read_dir(base.join("R")) {
                    let mut versions: Vec<PathBuf> = rd.flatten().map(|e| e.path()).collect();
                    versions.sort();
                    for ver in versions.into_iter().rev() {
                        v.push(ver.join("bin"));
                    }
                }
            }
        }
    } else {
        if let Some(home) = std::env::var_os("HOME") {
            v.push(PathBuf::from(home).join(".nix-profile/bin"));
        }
        if let Some(user) = std::env::var_os("USER") {
            v.push(Path::new("/etc/profiles/per-user").join(user).join("bin"));
        }
        for d in [
            "/run/current-system/sw/bin",
            "/usr/local/bin",
            "/usr/bin",
            "/usr/lib/rstudio",
        ] {
            v.push(d.into());
        }
    }
    v
}

/// `bin` as a program: a path is taken as is, a bare name is looked up on
/// PATH and then in [`extra_dirs`] (with .exe on Windows).
pub fn find_program(bin: &str) -> Option<PathBuf> {
    if bin.contains('/') || bin.contains('\\') {
        let p = PathBuf::from(bin);
        return p.is_file().then_some(p);
    }
    let names: Vec<String> = if cfg!(windows) && !bin.ends_with(".exe") {
        vec![format!("{bin}.exe"), bin.to_string()]
    } else {
        vec![bin.to_string()]
    };
    let path_dirs = std::env::var_os("PATH")
        .map(|p| std::env::split_paths(&p).collect::<Vec<_>>())
        .unwrap_or_default();
    path_dirs
        .into_iter()
        .chain(extra_dirs())
        .flat_map(|d| names.iter().map(move |n| d.join(n)).collect::<Vec<_>>())
        .find(|p| p.is_file())
}

/// Where `program` is installed, if it is.
pub fn find(program: Program, rstudio_bin: &str) -> Option<PathBuf> {
    match program {
        Program::R => find_program("R").or_else(|| find_program("Rscript")),
        // The desktop app, or RStudio Server's rserver (NixOS installs it).
        Program::Rstudio => find_program(rstudio_bin).or_else(|| find_program("rserver")),
    }
}

/// The second way, offered on the page after the first one failed.
#[derive(Clone, Debug, PartialEq)]
pub struct Fallback {
    pub script: &'static str,
    pub button: &'static str,
    pub warning: &'static str,
    /// Why the first way failed, with a page to read more.
    pub why: &'static str,
    pub url: &'static str,
    pub label: &'static str,
}

/// How to install a program on a family.
#[derive(Clone, Debug, PartialEq)]
pub enum Plan {
    /// A script the app runs: `sh -c` on Linux (as root when `admin`), a
    /// winget command line on Windows.
    Auto {
        script: String,
        admin: bool,
        /// Said on the page before the person clicks, when installing
        /// accepts a risk.
        warning: Option<&'static str>,
        /// Offered when the script fails: another way, with its own
        /// warning (NixOS RStudio: compile it when nothing is prebuilt).
        fallback: Option<Fallback>,
    },
    /// No package manager can do it; the person installs from `url`.
    /// `label` is the link's text: it says what the page is.
    Manual {
        url: &'static str,
        label: &'static str,
        why: &'static str,
    },
}

const POSIT_PAGE: &str = "https://posit.co/download/rstudio-desktop/";
const POSIT_LABEL: &str = "RStudio's download page at Posit";
const CRAN_PAGE: &str = "https://cran.r-project.org/";
/// Posit's newest RStudio Desktop builds. The Ubuntu one is Posit's build
/// for Debian 12+ and Ubuntu 22.04+; the RHEL 9 one also runs on Fedora.
const RSTUDIO_DEB: &str =
    "https://rstudio.org/download/latest/stable/desktop/jammy/rstudio-latest-amd64.deb";
const RSTUDIO_RPM: &str =
    "https://rstudio.org/download/latest/stable/desktop/rhel9/rstudio-latest-x86_64.rpm";

fn winget(id: &str) -> String {
    format!(
        "winget install --exact --id {id} --silent --accept-package-agreements --accept-source-agreements"
    )
}

/// The plan for `program` on `os`, on its own (RStudio's plan does not
/// include R; [`job_script`] adds it when R is missing).
pub fn plan(os: Os, program: Program) -> Plan {
    use Program::*;
    let auto = |script: &str, admin| Plan::Auto {
        script: script.to_string(),
        admin,
        warning: None,
        fallback: None,
    };
    match (os, program) {
        (Os::Windows, R) => auto(&winget("RProject.R"), false),
        (Os::Windows, Rstudio) => auto(&winget("Posit.RStudio"), false),
        (Os::Debian, R) => auto(
            "export DEBIAN_FRONTEND=noninteractive; apt-get update && apt-get install -y r-base",
            true,
        ),
        (Os::Debian, Rstudio) => auto(
            &format!(
                "export DEBIAN_FRONTEND=noninteractive; f=/tmp/rstudio-latest-amd64.deb; \
                 rm -f \"$f\"; apt-get update && \
                 (command -v curl >/dev/null || apt-get install -y curl ca-certificates) && \
                 curl -fL -o \"$f\" {RSTUDIO_DEB} && \
                 chmod 644 \"$f\" && apt-get install -y \"$f\"; \
                 s=$?; rm -f \"$f\"; exit $s"
            ),
            true,
        ),
        (Os::Fedora, R) => auto("dnf install -y R", true),
        (Os::Rhel, R) => auto(
            // R's build tools come from CRB, which EPEL's `crb` turns on.
            "dnf install -y epel-release && (crb enable || true) && dnf install -y R",
            true,
        ),
        (Os::Fedora | Os::Rhel, Rstudio) => auto(&format!("dnf install -y {RSTUDIO_RPM}"), true),
        (Os::Suse, R) => auto("zypper --non-interactive install R-base", true),
        (Os::Suse, Rstudio) => Plan::Manual {
            url: POSIT_PAGE,
            label: POSIT_LABEL,
            why: "Posit no longer makes RStudio for openSUSE, so the app cannot install it for you.",
        },
        // -Syu, not -S: the package lists may be missing or stale, and Arch
        // does not support syncing them without upgrading (partial upgrades
        // break). So installing R also brings the system up to date.
        (Os::Arch, R) => auto("pacman -Syu --noconfirm --needed r", true),
        (Os::Arch, Rstudio) => Plan::Manual {
            url: "https://aur.archlinux.org/packages/rstudio-desktop-bin",
            label: "RStudio in the Arch User Repository (AUR)",
            why: "On Arch, RStudio comes from the AUR, which pacman cannot install from.",
        },
        (Os::NixOs, R) => auto(
            "nix --extra-experimental-features 'nix-command flakes' profile install nixpkgs#R",
            false,
        ),
        // nixpkgs marks RStudio's Electron insecure (electron-41.10.7 on
        // 2026-12-18), refuses it, and cache.nixos.org has no prebuilt copy
        // of insecure packages: installing anyway means compiling Electron
        // (hours, more memory than a 7.6 GB machine has). pde's choice,
        // all three combined: try download-only first (--max-jobs 0 never
        // compiles), and when that fails explain, link, and offer to
        // compile with a stronger warning.
        // RStudio Server, not the desktop app: nixpkgs marks the desktop
        // app's Electron insecure and has no prebuilt copy of it, while the
        // server is prebuilt and needs neither root nor a system setting -
        // the backend runs it as the user on localhost (rstudio_server.rs).
        // --max-jobs 0: download only, never compile.
        (Os::NixOs, Rstudio) => auto(
            "nix --extra-experimental-features 'nix-command flakes' profile install --max-jobs 0 nixpkgs#rstudio-server",
            false,
        ),
        (Os::Other, R) => Plan::Manual {
            url: CRAN_PAGE,
            label: "R's download page (CRAN)",
            why: "The app does not know how to install programs on this system.",
        },
        (Os::Other, Rstudio) => Plan::Manual {
            url: POSIT_PAGE,
            label: POSIT_LABEL,
            why: "The app does not know how to install programs on this system.",
        },
    }
}

/// The scripts a job runs for `program`, in order: RStudio needs R, so R
/// goes first when it is missing and the system can install it. Each step
/// is (script, admin). None when the plan is manual.
pub fn job_steps(
    os: Os,
    program: Program,
    r_installed: bool,
    compile: bool,
) -> Option<Vec<(String, bool)>> {
    let mut steps = Vec::new();
    if program == Program::Rstudio && !r_installed {
        if let Plan::Auto { script, admin, .. } = plan(os, Program::R) {
            steps.push((script, admin));
        }
    }
    match plan(os, program) {
        Plan::Auto {
            fallback: Some(f),
            admin,
            ..
        } if compile => steps.push((f.script.to_string(), admin)),
        Plan::Auto { script, admin, .. } => steps.push((script, admin)),
        Plan::Manual { .. } => return None,
    }
    Some(steps)
}

/// Whether this process already runs as root (no pkexec needed then).
fn is_root() -> bool {
    if cfg!(windows) {
        return false;
    }
    std::fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|s| {
            s.lines()
                .find(|l| l.starts_with("Uid:"))
                .and_then(|l| l.split_whitespace().nth(1).map(|u| u == "0"))
        })
        .unwrap_or(false)
}

/// pkexec as a program that can actually raise privileges: on NixOS only
/// the setuid wrapper in /run/wrappers/bin can (the store copy cannot).
fn pkexec() -> Option<PathBuf> {
    let wrapper = PathBuf::from("/run/wrappers/bin/pkexec");
    if wrapper.is_file() {
        return Some(wrapper);
    }
    find_program("pkexec")
}

/// winget.exe. A bare "winget" is not enough: it sits in a folder that only
/// the user's own PATH names, and the copy of the app the MSI starts has
/// just the machine's PATH (2026-12-19: "program not found" on the first
/// real install). So that folder is searched too.
fn winget_exe() -> Option<PathBuf> {
    let path_dirs = std::env::var_os("PATH")
        .map(|p| std::env::split_paths(&p).collect::<Vec<_>>())
        .unwrap_or_default();
    let local = std::env::var_os("LOCALAPPDATA")
        .map(|l| PathBuf::from(l).join("Microsoft").join("WindowsApps"));
    first_winget(path_dirs.into_iter().chain(local))
}

/// The first of `dirs` holding winget.exe. Not `is_file`: winget.exe is an
/// app execution alias, a link that cannot be followed like a normal one.
fn first_winget(dirs: impl Iterator<Item = PathBuf>) -> Option<PathBuf> {
    dirs.map(|d| d.join("winget.exe"))
        .find(|p| p.symlink_metadata().is_ok())
}

/// The command line for one step.
fn step_command(script: &str, admin: bool) -> Result<tokio::process::Command, String> {
    if cfg!(windows) {
        // winget and its arguments: no shell involved.
        let Some(exe) = winget_exe() else {
            return Err(format!(
                "Windows' own installer program, winget, is not on this computer. Install \"App Installer\" from the Microsoft Store and try again, or install by hand: R from {CRAN_PAGE} and RStudio from {POSIT_PAGE}"
            ));
        };
        let mut c = tokio::process::Command::new(exe);
        c.args(script.split_whitespace().skip(1));
        #[cfg(windows)]
        {
            // No console window flashing up from the windowless app.
            c.creation_flags(0x0800_0000);
        }
        return Ok(c);
    }
    if admin && !is_root() {
        let Some(pk) = pkexec() else {
            return Err(format!(
                "This system has no pkexec to ask for your password. Run this in a terminal instead:\nsudo sh -c '{script}'"
            ));
        };
        let mut c = tokio::process::Command::new(pk);
        c.args(["sh", "-c", script]);
        Ok(c)
    } else {
        let mut c = tokio::process::Command::new("sh");
        c.args(["-c", script]);
        Ok(c)
    }
}

/// The current or last install.
#[derive(Clone, Debug)]
pub struct Job {
    pub program: Program,
    /// "running", "done" or "failed".
    pub state: &'static str,
    pub exit_code: Option<i32>,
    pub log: Vec<String>,
}

/// Most lines of output kept; the page shows the end.
const LOG_LINES: usize = 400;

static JOB: OnceLock<Arc<Mutex<Option<Job>>>> = OnceLock::new();

fn job() -> &'static Arc<Mutex<Option<Job>>> {
    JOB.get_or_init(|| Arc::new(Mutex::new(None)))
}

fn push_log(line: String) {
    if let Some(j) = job().lock().unwrap().as_mut() {
        j.log.push(line);
        if j.log.len() > LOG_LINES {
            let cut = j.log.len() - LOG_LINES;
            j.log.drain(..cut);
        }
    }
}

fn finish(state: &'static str, code: Option<i32>) {
    if let Some(j) = job().lock().unwrap().as_mut() {
        j.state = state;
        j.exit_code = code;
    }
}

/// Copy a child's output into the job log, line by line.
async fn pump<R: tokio::io::AsyncRead + Unpin>(stream: Option<R>) {
    if let Some(stream) = stream {
        let mut lines = BufReader::new(stream).lines();
        while let Ok(Some(l)) = lines.next_line().await {
            push_log(l);
        }
    }
}

/// Run the steps one after another, stopping at the first that fails.
async fn run_steps(steps: Vec<(String, bool)>) {
    for (script, admin) in steps {
        push_log(format!("$ {script}"));
        let mut cmd = match step_command(&script, admin) {
            Ok(c) => c,
            Err(e) => {
                push_log(e);
                finish("failed", None);
                return;
            }
        };
        cmd.stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        let mut child = match cmd.spawn() {
            Ok(c) => c,
            Err(e) => {
                push_log(format!("could not start: {e}"));
                finish("failed", None);
                return;
            }
        };
        let out = child.stdout.take();
        let err = child.stderr.take();
        let (status, _, _) = tokio::join!(child.wait(), pump(out), pump(err));
        match status {
            Ok(s) if s.success() => {}
            Ok(s) => {
                // pkexec answers 126 when the password dialog is dismissed.
                if admin && matches!(s.code(), Some(126 | 127)) {
                    push_log("The password was not given, so nothing was installed.".into());
                }
                finish("failed", s.code());
                return;
            }
            Err(e) => {
                push_log(format!("waiting for the installer failed: {e}"));
                finish("failed", None);
                return;
            }
        }
    }
    finish("done", Some(0));
}

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/install", get(status))
        .route("/api/install/{program}", post(start))
}

fn plan_json(p: &Plan) -> Value {
    match p {
        Plan::Auto {
            script,
            admin,
            warning,
            fallback,
        } => json!({
            "kind": "auto",
            "command": script,
            "admin": admin,
            "warning": warning,
            "fallback": fallback.as_ref().map(|f| json!({
                "command": f.script,
                "button": f.button,
                "warning": f.warning,
                "why": f.why,
                "url": f.url,
                "label": f.label,
            })),
        }),
        Plan::Manual { url, label, why } => {
            json!({ "kind": "manual", "url": url, "label": label, "why": why })
        }
    }
}

/// GET /api/install: the OS, each program's state and plan, and the
/// current or last job. Mirrored by `InstallStatus` in
/// frontend/fro/src/api/install.rs - change the two together.
async fn status(State(cfg): State<AppState>) -> Json<Value> {
    let (os, os_name) = detect();
    let programs: Vec<Value> = [Program::R, Program::Rstudio]
        .into_iter()
        .map(|p| {
            let path = find(p, &cfg.rstudio_bin);
            json!({
                "id": p.id(),
                "name": p.name(),
                "installed": path.is_some(),
                "path": path.map(|p| p.display().to_string()),
                "plan": plan_json(&plan(os, p)),
            })
        })
        .collect();
    let job = job().lock().unwrap().clone().map(|j| {
        json!({
            "program": j.program.id(),
            "state": j.state,
            "exit_code": j.exit_code,
            "log": j.log,
        })
    });
    Json(json!({ "os": os.id(), "os_name": os_name, "programs": programs, "job": job }))
}

/// `?compile=1`: take the plan's fallback (compile) instead of its script.
#[derive(serde::Deserialize, Default)]
struct StartQuery {
    #[serde(default, deserialize_with = "flag")]
    compile: bool,
}

fn flag<'de, D: serde::Deserializer<'de>>(d: D) -> Result<bool, D::Error> {
    let s: String = serde::Deserialize::deserialize(d)?;
    Ok(s == "1" || s == "true")
}

/// POST /api/install/{program}: start installing. Takes a JSON body (any;
/// `{}` will do) for the same reason as /api/rstudio/start: a foreign site
/// cannot send JSON here without a CORS preflight, which is never granted.
async fn start(
    State(cfg): State<AppState>,
    UrlPath(program): UrlPath<String>,
    Query(query): Query<StartQuery>,
    Json(_): Json<Value>,
) -> (StatusCode, Json<Value>) {
    let Some(program) = Program::from_id(&program) else {
        return (
            StatusCode::NOT_FOUND,
            Json(json!({ "error": format!("no program called {program}") })),
        );
    };
    if find(program, &cfg.rstudio_bin).is_some() {
        return (
            StatusCode::CONFLICT,
            Json(json!({ "error": format!("{} is already installed", program.name()) })),
        );
    }
    let (os, _) = detect();
    let r_installed = find(Program::R, &cfg.rstudio_bin).is_some();
    let Some(steps) = job_steps(os, program, r_installed, query.compile) else {
        return (
            StatusCode::UNPROCESSABLE_ENTITY,
            Json(
                json!({ "error": format!("{} has to be installed by hand on this system", program.name()) }),
            ),
        );
    };
    {
        let mut slot = job().lock().unwrap();
        if slot.as_ref().is_some_and(|j| j.state == "running") {
            return (
                StatusCode::CONFLICT,
                Json(json!({ "error": "another install is still running" })),
            );
        }
        *slot = Some(Job {
            program,
            state: "running",
            exit_code: None,
            log: Vec::new(),
        });
    }
    tracing::info!(program = program.id(), os = os.id(), "install started");
    tokio::spawn(run_steps(steps));
    (StatusCode::ACCEPTED, Json(json!({ "started": true })))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn families_from_os_release() {
        let cases = [
            ("ubuntu", "debian", Os::Debian),
            ("debian", "", Os::Debian),
            ("linuxmint", "ubuntu debian", Os::Debian),
            ("fedora", "", Os::Fedora),
            ("rocky", "rhel centos fedora", Os::Rhel),
            ("almalinux", "rhel centos fedora", Os::Rhel),
            ("rhel", "fedora", Os::Rhel),
            ("opensuse-tumbleweed", "opensuse suse", Os::Suse),
            ("opensuse-leap", "suse opensuse", Os::Suse),
            ("arch", "", Os::Arch),
            ("endeavouros", "arch", Os::Arch),
            ("nixos", "", Os::NixOs),
            ("alpine", "", Os::Other),
        ];
        for (id, like, want) in cases {
            assert_eq!(classify(id, like), want, "{id} / {like}");
        }
    }

    #[test]
    fn parses_quoted_values() {
        let text = "NAME=\"Ubuntu\"\nID=ubuntu\nID_LIKE=debian\nPRETTY_NAME=\"Ubuntu 24.04 LTS\"\n";
        assert_eq!(
            parse_os_release(text),
            ("ubuntu".into(), "debian".into(), "Ubuntu 24.04 LTS".into())
        );
    }

    #[test]
    fn rstudio_brings_r_when_missing() {
        let steps = job_steps(Os::Debian, Program::Rstudio, false, false).unwrap();
        assert_eq!(steps.len(), 2);
        assert!(steps[0].0.contains("r-base"));
        assert!(steps[1].0.contains("rstudio"));
        let steps = job_steps(Os::Debian, Program::Rstudio, true, false).unwrap();
        assert_eq!(steps.len(), 1);
    }

    #[test]
    fn manual_where_no_package_manager_can() {
        assert!(job_steps(Os::Arch, Program::Rstudio, true, false).is_none());
        assert!(job_steps(Os::Suse, Program::Rstudio, true, false).is_none());
        assert!(job_steps(Os::Arch, Program::R, false, false).is_some());
    }

    /// NixOS gets RStudio Server, prebuilt only: no insecure Electron, so
    /// no warning to accept and nothing that could start a compile.
    #[test]
    fn nixos_rstudio_is_the_prebuilt_server() {
        let steps = job_steps(Os::NixOs, Program::Rstudio, true, false).unwrap();
        assert_eq!(steps.len(), 1);
        assert!(steps[0].0.contains("nixpkgs#rstudio-server"));
        assert!(steps[0].0.contains("--max-jobs 0"));
        assert!(!steps[0].0.contains("INSECURE"));
        assert!(matches!(
            plan(Os::NixOs, Program::Rstudio),
            Plan::Auto {
                warning: None,
                fallback: None,
                admin: false,
                ..
            }
        ));
    }

    #[test]
    fn winget_found_beyond_the_path() {
        let base = std::env::temp_dir().join(format!("r-winget-test-{}", std::process::id()));
        let (empty, apps) = (base.join("empty"), base.join("WindowsApps"));
        std::fs::create_dir_all(&empty).unwrap();
        std::fs::create_dir_all(&apps).unwrap();
        assert_eq!(
            first_winget([empty.clone(), apps.clone()].into_iter()),
            None
        );
        std::fs::write(apps.join("winget.exe"), "").unwrap();
        assert_eq!(
            first_winget([empty, apps.clone()].into_iter()),
            Some(apps.join("winget.exe"))
        );
        std::fs::remove_dir_all(&base).unwrap();
    }

    #[test]
    fn root_only_where_needed() {
        for os in [Os::Debian, Os::Fedora, Os::Rhel, Os::Suse, Os::Arch] {
            assert!(matches!(
                plan(os, Program::R),
                Plan::Auto { admin: true, .. }
            ));
        }
        for os in [Os::NixOs, Os::Windows] {
            assert!(matches!(
                plan(os, Program::R),
                Plan::Auto { admin: false, .. }
            ));
        }
    }
}
