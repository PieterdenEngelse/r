use crate::api;
use dioxus::prelude::*;

#[component]
pub fn Home() -> Element {
    let health = use_resource(api::health);
    rsx! {
        div { class: "card max-w-xl bg-base-100 shadow-sm",
            div { class: "card-body",
                h1 { class: "card-title", "r" }
                // "backend unreachable" and "answered" stay distinct states.
                match &*health.read() {
                    None => rsx! { p { class: "text-sm opacity-70", "Asking the backend…" } },
                    Some(Err(e)) => rsx! { p { class: "text-sm text-error", "{e}" } },
                    Some(Ok(h)) => rsx! {
                        p { class: "text-sm",
                            "Backend {h.status.as_deref().unwrap_or(\"?\")}, version {h.version.as_deref().unwrap_or(\"?\")}"
                            if h.systemd == Some(true) { ", started by systemd" }
                        }
                    },
                }
            }
        }
    }
}
