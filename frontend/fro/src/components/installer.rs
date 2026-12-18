//! The install panel on the Rstudio page: R and RStudio, each installed or
//! with a button that installs it (or a link where the app cannot), and
//! the running install's output. The backend does the work
//! (backend/src/install.rs); this polls it while a job runs.
use crate::api::install::{self, InstallStatus, Program};
use dioxus::prelude::*;

/// How often the page asks for progress while an install runs.
const POLL_MS: u32 = 2000;
/// Output lines shown while an install runs.
const SHOWN_LINES: usize = 14;

fn running(s: &InstallStatus) -> bool {
    s.job
        .as_ref()
        .is_some_and(|j| j.state.as_deref() == Some("running"))
}

/// `on_done` fires when an install this page watched has finished well,
/// so the page around it can look for the program again.
#[component]
pub fn InstallPanel(#[props(default)] on_done: EventHandler<()>) -> Element {
    let mut status = use_resource(install::status);
    let mut start_error = use_signal(|| None::<String>);
    let mut watching = use_signal(|| false);

    // While a job runs, ask again every POLL_MS; when it ends well, say so.
    use_future(move || async move {
        loop {
            gloo_timers::future::TimeoutFuture::new(POLL_MS).await;
            let now = status
                .read()
                .as_ref()
                .and_then(|r| r.as_ref().ok())
                .cloned();
            match now {
                Some(s) if running(&s) => {
                    watching.set(true);
                    status.restart();
                }
                Some(s) if watching() => {
                    watching.set(false);
                    if s.job.as_ref().and_then(|j| j.state.as_deref()) == Some("done") {
                        on_done.call(());
                    }
                }
                _ => {}
            }
        }
    });

    let current = status.read().clone();
    let s = match current {
        None => {
            return rsx! { p { class: "text-sm text-base-content/70", "Checking what is installed…" } }
        }
        Some(Err(e)) => return rsx! { p { class: "text-sm text-error", "{e}" } },
        Some(Ok(s)) => s,
    };
    let busy = running(&s);
    let r_missing = s
        .programs
        .iter()
        .any(|p| p.id.as_deref() == Some("r") && p.installed != Some(true));
    let os_name = s.os_name.clone().unwrap_or_else(|| "this computer".into());

    rsx! {
        div { class: "flex flex-col gap-3 rounded-box bg-base-100 p-4 shadow-sm",
            p { class: "text-sm",
                "RStudio needs two programs: R, which runs your code, and RStudio, where you write it. The app can install them for you on {os_name}."
            }
            for p in s.programs.iter().cloned() {
                ProgramRow {
                    key: "{p.id.clone().unwrap_or_default()}",
                    failed: s
                        .job
                        .as_ref()
                        .is_some_and(|j| {
                            j.program == p.id && j.state.as_deref() == Some("failed")
                        }),
                    p,
                    busy,
                    brings_r: r_missing,
                    on_start: move |(id, compile): (String, bool)| {
                        start_error.set(None);
                        spawn(async move {
                            match install::start(&id, compile).await {
                                Ok(()) => {
                                    watching.set(true);
                                    status.restart();
                                }
                                Err(e) => start_error.set(Some(e)),
                            }
                        });
                    },
                }
            }
            if let Some(e) = start_error() {
                p { class: "text-sm text-error", "{e}" }
            }
            if let Some(job) = s.job.clone() {
                JobView { job, programs: s.programs.clone() }
            }
        }
    }
}

#[component]
fn ProgramRow(
    p: Program,
    busy: bool,
    brings_r: bool,
    /// The last job was this program's, and it failed: offer the fallback.
    failed: bool,
    on_start: EventHandler<(String, bool)>,
) -> Element {
    let id = p.id.clone().unwrap_or_default();
    let name = p.name.clone().unwrap_or_else(|| id.clone());
    let plan = p.plan.clone();
    let kind = plan
        .as_ref()
        .and_then(|pl| pl.kind.clone())
        .unwrap_or_default();
    let admin = plan.as_ref().and_then(|pl| pl.admin) == Some(true);
    let warning = plan.as_ref().and_then(|pl| pl.warning.clone());
    // A risky install says so before the button, and the button says
    // "anyway", so nobody accepts it without reading.
    let label = if warning.is_some() {
        format!("Install {name} anyway")
    } else {
        format!("Install {name}")
    };
    rsx! {
        if p.installed != Some(true) && kind == "auto" {
            if let Some(w) = warning.clone() {
                p { class: "text-sm text-warning", "{w}" }
            }
        }
        div { class: "flex flex-wrap items-center gap-3",
            span { class: "w-24 font-semibold", "{name}" }
            if p.installed == Some(true) {
                span { class: "text-sm text-success", title: p.path.clone().unwrap_or_default(), "Installed" }
            } else if kind == "auto" {
                button {
                    class: "btn btn-primary btn-sm",
                    disabled: busy,
                    onclick: {
                        let id = id.clone();
                        move |_| on_start.call((id.clone(), false))
                    },
                    "{label}"
                }
                span { class: "text-sm text-base-content/70",
                    if id == "rstudio" && brings_r { "Installs R first. " }
                    if admin { "You will be asked for your password." }
                }
            } else {
                span { class: "text-sm text-base-content/70",
                    "{plan.as_ref().and_then(|pl| pl.why.clone()).unwrap_or_default()} "
                    if let Some(url) = plan.as_ref().and_then(|pl| pl.url.clone()) {
                        a {
                            class: "link link-primary",
                            href: "{url}",
                            target: "_blank",
                            rel: "noopener noreferrer",
                            {plan.as_ref().and_then(|pl| pl.label.clone()).unwrap_or_else(|| format!("Download {name}"))}
                        }
                    }
                }
            }
        }
        if failed && p.installed != Some(true) {
            if let Some(f) = plan.as_ref().and_then(|pl| pl.fallback.clone()) {
                div { class: "flex flex-col gap-2 rounded bg-base-200 p-3",
                    p { class: "text-sm",
                        "{f.why.clone().unwrap_or_default()} "
                        if let Some(url) = f.url.clone() {
                            a {
                                class: "link link-primary",
                                href: "{url}",
                                target: "_blank",
                                rel: "noopener noreferrer",
                                "{f.label.clone().unwrap_or_default()}"
                            }
                        }
                    }
                    p { class: "text-sm text-warning", "{f.warning.clone().unwrap_or_default()}" }
                    button {
                        class: "btn btn-warning btn-sm self-start",
                        disabled: busy,
                        onclick: {
                            let id = id.clone();
                            move |_| on_start.call((id.clone(), true))
                        },
                        "{f.button.clone().unwrap_or_default()}"
                    }
                }
            }
        }
    }
}

#[component]
fn JobView(job: install::Job, programs: Vec<Program>) -> Element {
    let name = programs
        .iter()
        .find(|p| p.id == job.program)
        .and_then(|p| p.name.clone())
        .unwrap_or_else(|| "the program".into());
    let (class, text) = match job.state.as_deref() {
        Some("running") => (
            "text-sm",
            format!(
                "Installing {name}. This can take several minutes; you can keep using the app."
            ),
        ),
        Some("done") => ("text-sm text-success", format!("{name} is installed.")),
        _ => (
            "text-sm text-error",
            format!("Installing {name} did not work. The last lines below say why."),
        ),
    };
    let start = job.log.len().saturating_sub(SHOWN_LINES);
    let tail = job.log[start..].join("\n");
    rsx! {
        p { class, "{text}" }
        if !tail.is_empty() {
            pre { class: "max-h-72 overflow-auto rounded bg-base-200 px-3 py-2 font-mono text-xs whitespace-pre-wrap",
                "{tail}"
            }
        }
    }
}
