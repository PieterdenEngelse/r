//! Rules: how to write an R script, for beginners, as tiles in groups.
//! Each tile: a title, one plain sentence, and an info button whose text
//! lives in tile_info.rs under ("Rules", title).
use crate::components::InfoButton;
use crate::pages::tile_info::info;
use dioxus::prelude::*;

/// One tile: a rule and one plain sentence.
#[derive(PartialEq)]
struct Rule {
    title: &'static str,
    about: &'static str,
}

/// A group of tiles under one heading.
#[derive(PartialEq)]
struct Group {
    title: &'static str,
    blurb: &'static str,
    info: &'static str,
    items: &'static [Rule],
}

const RULES_INFO: &str = r#"An R script is a plain text file whose name ends in .R. It holds the commands you would otherwise type in the Console, one after another, so you can run them again tomorrow and get the same result.

R reads a script from top to bottom. In RStudio you can run one line at a time to see what each does, or the whole file at once.

A few rules decide whether R understands what you wrote: capitals matter, text goes between quotes, and every bracket you open must be closed. Other rules are habits that keep a script easy to read, for you and for others: clear names, spaces around the arrow, and a comment that says why, starting with #.

When R stops with an error, it is often one of these rules: a name typed with a different capital, a missing quote, or a bracket left open."#;

const GROUPS: &[Group] = &[
    Group {
        title: "Running a script",
        blurb: "Where a script lives and how R runs it.",
        info: r#"A script is how you keep your work. Typing in the Console is fine for trying something once, but what you type there is gone when you close R. A script you can save, run again, fix and share.

These tiles cover the file itself, the order in which R reads it, the keys that run it in RStudio, and why the packages it needs go at the very top."#,
        items: &[
            Rule {
                title: "The .R file",
                about: "A script is a plain text file whose name ends in .R.",
            },
            Rule {
                title: "Top to bottom",
                about: "R runs a script line by line, from the first line to the last.",
            },
            Rule {
                title: "Running it",
                about: "Ctrl+Enter runs the current line; Ctrl+Shift+S runs the whole file.",
            },
            Rule {
                title: "Packages first",
                about: "Load every package the script needs with library() at the top.",
            },
        ],
    },
    Group {
        title: "Syntax",
        blurb: "What R needs to understand a line. Break one of these and R stops with an error.",
        info: r#"Syntax is the set of rules for how code must be written, like spelling and punctuation in a language. A person can read a sentence with a spelling mistake; R cannot. If a line breaks one of these rules, R stops and shows an error, or worse, does something other than you meant.

Most beginner errors come from just a few of them: a capital letter in the wrong place, a missing quote, or a bracket that was opened and never closed. When R gives an error you do not understand, check those three first."#,
        items: &[
            Rule {
                title: "Capitals matter",
                about: "Age and age are two different names.",
            },
            Rule {
                title: "The arrow",
                about: "Store a value under a name with the arrow, <-.",
            },
            Rule {
                title: "Comments",
                about: "Everything after # on a line is a note for people; R skips it.",
            },
            Rule {
                title: "Quotes",
                about: "Text goes between quotes. A number in quotes is text, not a number.",
            },
            Rule {
                title: "Brackets",
                about: "Round, square and curly brackets each have their own job, and every one must be closed.",
            },
            Rule {
                title: "Counting from 1",
                about: "The first value is number 1, not 0.",
            },
            Rule {
                title: "Names",
                about: "A name starts with a letter and holds letters, digits, dots and underscores.",
            },
            Rule {
                title: "TRUE and FALSE",
                about: "Write them in full and in capitals.",
            },
            Rule {
                title: "Unfinished lines",
                about: "A line that stops halfway, such as after a comma, goes on on the next line.",
            },
        ],
    },
    Group {
        title: "Good habits",
        blurb: "R runs the code without them, but they keep a script easy to read and to run again.",
        info: r#"These are not rules R enforces. A script that ignores all of them can still run. They are habits that most R users share, written down in style guides such as the tidyverse style guide.

They matter because you will read a script far more often than you write it: tomorrow, next month, or when someone else gets it. A script with clear names, even spacing and no hidden dependence on your own computer is quicker to understand, easier to fix, and gives the same result every time it runs."#,
        items: &[
            Rule {
                title: "Clear names",
                about: "Use lowercase words joined by underscores, such as total_sales.",
            },
            Rule {
                title: "Spaces",
                about: "Put spaces around the arrow and around + or =, and after every comma.",
            },
            Rule {
                title: "Indenting",
                about: "Move code inside curly brackets two spaces to the right.",
            },
            Rule {
                title: "No fixed folders",
                about: "Use an RStudio Project instead of a folder path from your own computer.",
            },
            Rule {
                title: "Start clean",
                about: "Restart R to start fresh, instead of clearing everything from inside the script.",
            },
            Rule {
                title: "Repeatable chance",
                about: "Call set.seed() before anything random, so every run gives the same result.",
            },
            Rule {
                title: "One job per script",
                about: "Split long work into numbered scripts, such as load, clean and plot.",
            },
            Rule {
                title: "Checking style",
                about: "The lintr package points out style problems; styler tidies the layout for you.",
            },
        ],
    },
];

/// Titles take a fixed width so every info button in a column of tiles
/// sits at the same distance from the left. Wide enough for "One job per
/// script" on one line.
const TILE_TITLE_W: &str = "w-48 shrink-0";
/// The tile title plus the card's 1.5rem padding, so heading buttons line
/// up with the first column of tiles.
const HEADING_W: &str = "w-[13.5rem] shrink-0";

#[component]
pub fn Rules() -> Element {
    rsx! {
        div { class: "flex flex-col gap-6",
            div {
                div { class: "flex items-center gap-2",
                    h1 { class: "{HEADING_W} text-2xl font-semibold", "Rules" }
                    InfoButton { title: "Rules", body: RULES_INFO }
                }
                p { class: "text-sm text-base-content/70",
                    "What R needs from a script to understand it, and the habits that keep it readable."
                }
            }
            for g in GROUPS.iter() {
                GroupSection { key: "{g.title}", g }
            }
        }
    }
}

#[component]
fn GroupSection(g: &'static Group) -> Element {
    rsx! {
        section { class: "flex flex-col gap-3",
            div {
                div { class: "flex items-center gap-2",
                    h2 { class: "{HEADING_W} text-xl font-semibold", "{g.title}" }
                    InfoButton { title: g.title, body: g.info }
                }
                p { class: "text-sm text-base-content/70", "{g.blurb}" }
            }
            div { class: "grid grid-cols-1 gap-4 sm:grid-cols-2 lg:grid-cols-3",
                for r in g.items.iter() {
                    Tile { key: "{r.title}", r }
                }
            }
        }
    }
}

#[component]
fn Tile(r: &'static Rule) -> Element {
    rsx! {
        div { class: "card bg-base-100 shadow-sm",
            div { class: "card-body gap-3",
                div { class: "flex items-center gap-2",
                    h3 { class: "{TILE_TITLE_W} card-title", "{r.title}" }
                    if let Some(body) = info("Rules", r.title) {
                        InfoButton { title: r.title, body }
                    }
                }
                p { class: "text-sm", "{r.about}" }
            }
        }
    }
}
