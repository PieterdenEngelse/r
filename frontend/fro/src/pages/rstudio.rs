//! RStudio as tiles: the four panes, then the shortcuts a beginner needs.
//! Static reference content, no backend call.
use crate::api;
use crate::components::{InfoButton, InstallPanel};
use crate::pages::tile_info::info;
use dioxus::prelude::*;

/// One pane of the default four-pane layout.
#[derive(PartialEq)]
struct Pane {
    name: &'static str,
    /// Where it sits in the default layout.
    position: &'static str,
    tabs: &'static [&'static str],
    about: &'static str,
}

const PANES: &[Pane] = &[
    Pane {
        name: "Source",
        position: "top left",
        tabs: &["Scripts"],
        about: "Where you write your code and save it in a file.",
    },
    Pane {
        name: "Console",
        position: "bottom left",
        tabs: &["Console"],
        about: "Where R runs your code and shows the answer.",
    },
    Pane {
        name: "Environment",
        position: "top right",
        tabs: &["Environment", "History"],
        about: "Everything you have created so far, and the commands you ran.",
    },
    Pane {
        name: "Output",
        position: "bottom right",
        tabs: &["Files", "Plots", "Packages", "Help"],
        about: "Your files, your plots, the packages you installed, and help pages.",
    },
];

/// A shortcut, Windows/Linux keys first, then macOS.
#[derive(PartialEq)]
struct Shortcut {
    action: &'static str,
    keys: &'static str,
    mac: &'static str,
}

const SHORTCUTS: &[Shortcut] = &[
    Shortcut {
        action: "Run the current line",
        keys: "Ctrl+Enter",
        mac: "Cmd+Return",
    },
    Shortcut {
        action: "Run the whole script",
        keys: "Ctrl+Shift+Enter",
        mac: "Cmd+Shift+Return",
    },
    Shortcut {
        action: "Type <-",
        keys: "Alt+-",
        mac: "Option+-",
    },
    Shortcut {
        action: "Clear the console",
        keys: "Ctrl+L",
        mac: "Ctrl+L",
    },
];

#[component]
pub fn Rstudio() -> Element {
    rsx! {
        div { class: "flex flex-col gap-6",
            div { class: "flex flex-wrap items-center gap-4",
                h1 { class: "text-2xl font-semibold", "Rstudio" }
                StartRstudio {}
            }
            section { class: "flex flex-col gap-3",
                div {
                    h2 { class: "text-xl font-semibold", "Panes" }
                    p { class: "text-sm opacity-70",
                        "RStudio opens with four panes."
                    }
                }
                div { class: "grid grid-cols-1 gap-4 sm:grid-cols-2",
                    for p in PANES.iter() {
                        PaneTile { key: "{p.name}", p }
                    }
                }
            }
            section { class: "flex flex-col gap-3",
                div {
                    h2 { class: "text-xl font-semibold", "Shortcuts" }
                    p { class: "text-sm opacity-70",
                        "Windows and Linux on top, Mac below."
                    }
                }
                div { class: "grid grid-cols-1 gap-4 sm:grid-cols-2 lg:grid-cols-4",
                    for s in SHORTCUTS.iter() {
                        ShortcutTile { key: "{s.action}", s }
                    }
                }
            }
        }
    }
}

#[component]
fn PaneTile(p: &'static Pane) -> Element {
    rsx! {
        div { class: "card bg-base-100 shadow-sm",
            div { class: "card-body gap-3",
                div { class: "flex items-center justify-between gap-2",
                    div { class: "flex items-center gap-2",
                        h3 { class: "card-title", "{p.name}" }
                        if let Some(body) = info("Rstudio", p.name) {
                            InfoButton { title: p.name, body }
                        }
                    }
                    span { class: "badge badge-primary badge-outline text-xs", "{p.position}" }
                }
                p { class: "text-sm", "{p.about}" }
                div { class: "mt-auto flex flex-wrap gap-2",
                    for t in p.tabs.iter() {
                        span { key: "{t}", class: "badge badge-outline font-mono text-xs", "{t}" }
                    }
                }
            }
        }
    }
}

#[component]
fn ShortcutTile(s: &'static Shortcut) -> Element {
    rsx! {
        div { class: "card bg-base-100 shadow-sm",
            div { class: "card-body gap-2",
                div { class: "flex items-center gap-2",
                    h3 { class: "text-sm font-semibold", "{s.action}" }
                    if let Some(body) = info("Rstudio", s.action) {
                        InfoButton { title: s.action, body }
                    }
                }
                div { class: "flex flex-col items-start gap-1",
                    kbd { class: "kbd font-mono text-xs", "{s.keys}" }
                    kbd { class: "kbd font-mono text-xs opacity-70", "{s.mac}" }
                }
            }
        }
    }
}

/// What happened to the last click on "Start RStudio".
#[derive(Clone, PartialEq)]
enum Launch {
    Idle,
    Starting,
    /// Running; RStudio Server's address when that is what started.
    Started(Option<String>),
    Failed(String),
}

/// A new, empty browser tab, opened while the click is still being
/// handled: a tab opened later, after the backend answers, would be
/// blocked as a popup. None when the browser blocks it anyway.
fn blank_tab() -> Option<web_sys::Window> {
    web_sys::window()?
        .open_with_url_and_target("about:blank", "_blank")
        .ok()
        .flatten()
}

/// "Start RStudio" when the backend finds it installed, "Install RStudio"
/// when it does not. A backend that cannot be reached is said so, not
/// taken to mean "not installed".
#[component]
fn StartRstudio() -> Element {
    let mut found = use_resource(api::rstudio);
    let mut launch = use_signal(|| Launch::Idle);
    let state = found.read().clone();
    // RStudio Server opens in a browser tab rather than its own window.
    let server = matches!(&state, Some(Ok(r)) if r.kind.as_deref() == Some("server"));
    let start = move |_| {
        launch.set(Launch::Starting);
        let tab = if server { blank_tab() } else { None };
        spawn(async move {
            launch.set(match api::start_rstudio().await {
                Ok(url) => {
                    if let (Some(tab), Some(u)) = (&tab, &url) {
                        let _ = tab.location().set_href(u);
                    }
                    Launch::Started(url)
                }
                Err(e) => {
                    if let Some(tab) = &tab {
                        let _ = tab.close();
                    }
                    Launch::Failed(e)
                }
            });
        });
    };
    match &state {
        None => rsx! { span { class: "text-sm text-base-content/70", "Looking for RStudio…" } },
        Some(Err(e)) => rsx! { span { class: "text-sm text-error", "{e}" } },
        Some(Ok(r)) if r.installed == Some(true) => rsx! {
            button {
                class: "btn btn-primary btn-sm",
                title: r.path.clone().unwrap_or_default(),
                disabled: launch() == Launch::Starting,
                onclick: start,
                "Start RStudio"
            }
            match launch() {
                Launch::Idle => rsx! {},
                Launch::Starting => rsx! { span { class: "text-sm text-base-content/70", "Starting…" } },
                Launch::Started(None) => rsx! { span { class: "text-sm text-success", "RStudio is starting; its window opens in a moment." } },
                // RStudio Server: opened in a new tab; the link reopens it,
                // or opens it when the browser blocked the tab.
                Launch::Started(Some(url)) => rsx! {
                    span { class: "text-sm text-success", "RStudio opens in a new browser tab." }
                    a {
                        class: "link link-primary",
                        href: "{url}",
                        target: "_blank",
                        rel: "noopener noreferrer",
                        "Open RStudio"
                    }
                },
                Launch::Failed(e) => rsx! { span { class: "text-sm text-error", "{e}" } },
            }
        },
        // Not installed: the app installs R and RStudio itself where it
        // can (components/installer.rs), then looks for RStudio again.
        Some(Ok(_)) => rsx! {
            InstallPanel { on_done: move |_| found.restart() }
        },
    }
}
