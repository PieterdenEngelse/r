//! Info button: the same object as ldap's and glpi-inv's - same icon
//! geometry, same flat #7C2A02 brand colour in both themes, same dialog.
//! Trimmed to what this app uses so far: a title and a body. Port the
//! sections/links/scroll-lock from glpi-inv's info.rs when a panel needs them.
//!
//! VOICE: written for someone using the app. Say "the app", never "the
//! backend" or "the frontend"; R terms are fine.
//!
//! Avoid the obvious daisyUI word for this overlay in prose: Tailwind scans
//! comments too and would pull that whole component into output.css.
use dioxus::prelude::*;

pub const PARAM_ICON_BUTTON_CLASS: &str =
    "w-6 h-6 min-w-6 min-h-6 shrink-0 rounded flex items-center justify-center cursor-pointer hover:opacity-80";
pub const PARAM_ICON_BUTTON_STYLE: &str = "background-color:#7C2A02;border:1px solid #7C2A02;";
pub const INFO_ICON_SVG_CLASS: &str = "w-5 h-5 text-white";

/// An "i" drawn rather than typeset, so it stays centred without a font.
#[component]
pub fn InfoIcon() -> Element {
    rsx! {
        svg {
            xmlns: "http://www.w3.org/2000/svg",
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "1.5",
            class: "{INFO_ICON_SVG_CLASS}",
            circle { cx: "12", cy: "12", r: "9" }
            line { x1: "12", y1: "8", x2: "12", y2: "14", stroke_width: "1.5" }
            circle { cx: "12", cy: "6.3", r: "1", fill: "currentColor", stroke: "none" }
        }
    }
}

/// Class for a paragraph in the dialog after the first, so markup passed as
/// children matches the paragraphs split out of `body`.
/// Paragraphs keep their bottom margin (not a top one), so a paragraph at
/// the top of the second newspaper column lines up with the first.
pub const INFO_PARA_CLASS: &str =
    "mb-3 break-inside-avoid text-sm leading-relaxed text-base-content/80";

/// Body length (characters) above which a modal opens wider and flows its
/// text over two newspaper columns, so a long explanation fits unscrolled
/// instead of running down one narrow column.
const LONG_BODY: usize = 700;

/// A phrase in a modal's `body` that becomes a link opening a modal of its
/// own, on top - for a word a beginner may not know.
#[derive(PartialEq, Clone, Copy)]
pub struct Term {
    /// The exact words in the body; the first whole-word use is linked.
    pub phrase: &'static str,
    pub title: &'static str,
    pub body: &'static str,
}

/// Whether `word` sits at byte `at` of `text` as a whole word.
fn whole_word(text: &str, at: usize, word: &str) -> bool {
    let before = text[..at].chars().next_back();
    let after = text[at + word.len()..].chars().next();
    let edge = |c: Option<char>| c.is_none_or(|c| !(c.is_alphanumeric() || c == '_'));
    edge(before) && edge(after)
}

/// The paragraphs of `body`, each cut into runs of text; a run with an
/// index is the first whole-word use of that term in the whole body.
fn linked_paragraphs(body: &str, terms: &[Term]) -> Vec<Vec<(String, Option<usize>)>> {
    let mut left: Vec<usize> = (0..terms.len()).collect();
    let mut out = Vec::new();
    for para in body.split("\n\n").map(str::trim).filter(|p| !p.is_empty()) {
        let mut runs = Vec::new();
        let mut rest = para;
        loop {
            let next = left
                .iter()
                .enumerate()
                .filter_map(|(slot, &k)| {
                    let w = terms[k].phrase;
                    rest.match_indices(w)
                        .find(|(at, _)| whole_word(rest, *at, w))
                        .map(|(at, _)| (at, slot, k))
                })
                .min();
            let Some((at, slot, k)) = next else {
                runs.push((rest.to_string(), None));
                break;
            };
            if at > 0 {
                runs.push((rest[..at].to_string(), None));
            }
            let len = terms[k].phrase.len();
            runs.push((rest[at..at + len].to_string(), Some(k)));
            rest = &rest[at + len..];
            left.remove(slot);
        }
        out.push(runs);
    }
    out
}

/// Orange for a sentence that must not be missed: orange-500 on the dark
/// theme, the darker orange-700 on light so it stays readable on white.
const HIGHLIGHT_CLASS: &str = "font-medium text-orange-500 [[data-theme=light]_&]:text-orange-700";

/// `text` cut into runs, each marked when it is one of the `highlight`
/// phrases.
fn highlighted(text: &str, highlight: &[&str]) -> Vec<(String, bool)> {
    let mut out = Vec::new();
    let mut rest = text;
    while let Some((at, len)) = highlight
        .iter()
        .filter_map(|h| rest.find(h).map(|at| (at, h.len())))
        .min()
    {
        if at > 0 {
            out.push((rest[..at].to_string(), false));
        }
        out.push((rest[at..at + len].to_string(), true));
        rest = &rest[at + len..];
    }
    if !rest.is_empty() {
        out.push((rest.to_string(), false));
    }
    out
}

/// A button that explains the thing it sits next to. Owns its open state.
/// `body` is split into paragraphs on a blank line; `children` render after
/// it, for paragraphs that need markup (a coloured term) a string cannot hold.
///
/// `label` draws the trigger as a text link instead of the icon - for a term
/// inside running text, which can then open its own modal, even from inside
/// another one. `wide` lets a long modal take the whole window, so it fits
/// unscrolled (see CLAUDE.md: modals never scroll if avoidable); a short
/// one stays narrow so its lines do not run across the whole screen.
///
/// `trigger` replaces both with any markup - the header's status light is a
/// coloured dot that opens its details this way - and `trigger_title` is its
/// hover text.
#[component]
pub fn InfoButton(
    title: String,
    #[props(default)] body: String,
    #[props(default)] label: Option<String>,
    #[props(default)] wide: bool,
    #[props(default)] trigger: Option<Element>,
    #[props(default)] trigger_title: Option<String>,
    /// Phrases in `body` that open their own modal.
    #[props(default)]
    terms: &'static [Term],
    /// Phrases in `body` drawn in orange.
    #[props(default)]
    highlight: &'static [&'static str],
    #[props(default)] children: Element,
) -> Element {
    let mut open = use_signal(|| false);

    rsx! {
        match (trigger, label) {
            (Some(t), _) => rsx! {
                button {
                    class: "flex cursor-pointer items-center",
                    title: trigger_title.unwrap_or_default(),
                    aria_label: "{title}",
                    onclick: move |_| open.set(true),
                    {t}
                }
            },
            (None, Some(l)) => rsx! {
                button {
                    class: "link link-primary",
                    aria_label: "What \"{title}\" is",
                    onclick: move |_| open.set(true),
                    "{l}"
                }
            },
            (None, None) => rsx! {
                button {
                    class: "{PARAM_ICON_BUTTON_CLASS}",
                    style: "{PARAM_ICON_BUTTON_STYLE}",
                    title: "What this is",
                    aria_label: "What \"{title}\" means",
                    onclick: move |_| open.set(true),
                    InfoIcon {}
                }
            },
        }

        if open() {
            InfoModal { title, body, wide, terms, highlight, onclose: move |_| open.set(false), {children} }
        }
    }
}

/// The overlay itself, for a caller that keeps its own open state - such as
/// a drawing whose words each open their own modal. Rendered only while
/// open; `onclose` fires on the backdrop, Close and Escape.
#[component]
pub fn InfoModal(
    title: String,
    #[props(default)] body: String,
    #[props(default)] wide: bool,
    /// Force the wide two-column layout, for content passed as children
    /// (whose length `body` cannot tell).
    #[props(default)]
    long: bool,
    /// Phrases in `body` that open their own modal.
    #[props(default)]
    terms: &'static [Term],
    /// Phrases in `body` drawn in orange.
    #[props(default)]
    highlight: &'static [&'static str],
    onclose: EventHandler<()>,
    #[props(default)] children: Element,
) -> Element {
    let long = !wide && (long || body.len() > LONG_BODY);
    let box_class = if wide {
        "max-h-full w-full max-w-none"
    } else if long {
        "max-h-[90vh] w-full max-w-5xl"
    } else {
        "max-h-[90vh] w-full max-w-2xl"
    };
    rsx! {
        div {
            class: "fixed inset-0 z-[100] flex items-center justify-center bg-black/60 p-4 backdrop-blur-sm",
            onclick: move |_| onclose.call(()),
            // Focusable and focused on mount, so Escape reaches the handler.
            tabindex: "-1",
            onmounted: move |e: Event<MountedData>| async move {
                let _ = e.set_focus(true).await;
            },
            // Stops here, so Escape in a modal opened from inside another
            // closes only the top one, not every modal it bubbles through.
            onkeydown: move |e: Event<KeyboardData>| {
                if e.key() == Key::Escape {
                    e.stop_propagation();
                    onclose.call(());
                }
            },
            div {
                // whitespace-normal: a parent such as .stat-title may be
                // nowrap, and it inherits through position: fixed.
                class: "{box_class} overflow-x-hidden overflow-y-auto whitespace-normal rounded-box border border-base-300 bg-base-100 p-5 font-sans font-normal shadow-2xl",
                onclick: move |e: Event<MouseData>| e.stop_propagation(),
                div { class: "mb-3 flex items-start justify-between gap-3",
                    h3 { class: "text-xl font-semibold", "{title}" }
                    button {
                        class: "btn btn-ghost btn-sm",
                        onclick: move |_| onclose.call(()),
                        "Close"
                    }
                }
                // Newspaper flow when long: text runs down the first column
                // and continues at the top of the second.
                div { class: if long { "gap-8 md:columns-2" } else { "" },
                    for (i , runs) in linked_paragraphs(&body, terms).into_iter().enumerate() {
                        p { key: "{i}", class: INFO_PARA_CLASS,
                            for (j , (words , term)) in runs.into_iter().enumerate() {
                                match term {
                                    Some(k) => rsx! {
                                        InfoButton {
                                            key: "{j}",
                                            title: terms[k].title,
                                            body: terms[k].body,
                                            label: words,
                                        }
                                    },
                                    None => rsx! {
                                        span { key: "{j}",
                                            for (h , (part , orange)) in highlighted(&words, highlight).into_iter().enumerate() {
                                                span {
                                                    key: "{h}",
                                                    class: if orange { HIGHLIGHT_CLASS } else { "" },
                                                    "{part}"
                                                }
                                            }
                                        }
                                    },
                                }
                            }
                        }
                    }
                    {children}
                }
            }
        }
    }
}
