//! Operators: R's symbols for sums, storing, comparing and combining, as
//! tiles. Each tile: a name, one plain sentence, an info button (text in
//! tile_info.rs) and "Examples in R code" - every output there is what R
//! really prints; check it in R after changing one.
use crate::components::{InfoButton, InfoModal};
use crate::pages::examples::{Example, ExampleList};
use crate::pages::tile_info::info;
use dioxus::prelude::*;

#[derive(PartialEq)]
struct Operator {
    name: &'static str,
    about: &'static str,
    examples: &'static [Example],
}

const OPERATORS_INFO: &str = r#"An operator is a symbol that does something with the values on either side of it, such as + in 2 + 3. It is a short way to write a function: R reads 2 + 3 as the function + given 2 and 3.

Operators fall into a few groups: arithmetic for sums, assignment for storing values under a name, comparison for asking questions, logical for combining those questions, and a few others that do not fit a group.

Put a space on each side of an operator, as in x <- 5 and age > 18. R does not need the spaces, but they make your code much easier to read.

Most operators work on whole vectors at once, value by value: add two vectors and the first values are added, then the second, and so on."#;

const OPERATORS: &[Operator] = &[
    Operator {
        name: "Arithmetic",
        about: "Do math, like + and *.",
        examples: &[
            (
                "Add, subtract, multiply, divide.",
                "5 + 3\n10 - 4\n6 * 7\n7 / 2",
                "[1] 8\n[1] 6\n[1] 42\n[1] 3.5",
            ),
            ("A power: 2 times 2 times 2.", "2 ^ 3", "[1] 8"),
            (
                "Whole-number division, and the remainder.",
                "7 %/% 2\n7 %% 2",
                "[1] 3\n[1] 1",
            ),
            (
                "Multiplying goes first, unless you add brackets.",
                "2 + 3 * 4\n(2 + 3) * 4",
                "[1] 14\n[1] 20",
            ),
            (
                "Every value of a vector at once.",
                "c(1, 2, 3) * 10",
                "[1] 10 20 30",
            ),
        ],
    },
    Operator {
        name: "Assignment",
        about: "Store values in variables, like <-.",
        examples: &[
            ("Store 5 under the name x; R prints nothing.", "x <- 5", ""),
            ("Type the name to see the value.", "x", "[1] 5"),
            (
                "Use the old value to make the new one.",
                "x <- x + 1\nx",
                "[1] 6",
            ),
            ("The arrow can point the other way.", "10 -> y\ny", "[1] 10"),
            ("A single equals sign works too.", "z = 3\nz", "[1] 3"),
        ],
    },
    Operator {
        name: "Comparison",
        about: "Compare values, like == and >.",
        examples: &[
            (
                "Greater than, equal to, not equal to.",
                "5 > 3\n5 == 5\n5 != 3",
                "[1] TRUE\n[1] TRUE\n[1] TRUE",
            ),
            ("Capitals matter.", "\"apple\" == \"Apple\"", "[1] FALSE"),
            (
                "One answer per value.",
                "ages <- c(12, 25, 40)\nages >= 18",
                "[1] FALSE  TRUE  TRUE",
            ),
            (
                "Decimals are stored almost exactly.",
                "0.1 + 0.2 == 0.3",
                "[1] FALSE",
            ),
        ],
    },
    Operator {
        name: "Logical",
        about: "Combine conditions, like & and |.",
        examples: &[
            (
                "And, or, not.",
                "TRUE & FALSE\nTRUE | FALSE\n!TRUE",
                "[1] FALSE\n[1] TRUE\n[1] FALSE",
            ),
            (
                "Ages over 15 and under 30: name ages on both sides.",
                "ages <- c(12, 25, 40)\nages > 15 & ages < 30",
                "[1] FALSE  TRUE FALSE",
            ),
            (
                "Under 15 or over 30.",
                "ages < 15 | ages > 30",
                "[1]  TRUE FALSE  TRUE",
            ),
            ("Not 18 or over.", "!(ages >= 18)", "[1]  TRUE FALSE FALSE"),
        ],
    },
    Operator {
        name: "Miscellaneous",
        about: "Other useful operators, like : and %in%.",
        examples: &[
            (
                "Whole numbers in a row, up or down.",
                "1:5\n5:1",
                "[1] 1 2 3 4 5\n[1] 5 4 3 2 1",
            ),
            ("Is the value in the set?", "3 %in% c(1, 2, 3)", "[1] TRUE"),
            (
                "One answer per value on the left.",
                "c(\"apple\", \"kiwi\") %in% c(\"apple\", \"pear\")",
                "[1]  TRUE FALSE",
            ),
            (
                "Take a part out by name.",
                "person <- list(name = \"Ann\", age = 30)\nperson$age",
                "[1] 30",
            ),
            (
                "The pipe passes a value on to a function.",
                "c(1, 4, 9) |> sqrt()",
                "[1] 1 2 3",
            ),
        ],
    },
];

/// Wide enough for "Miscellaneous" on one line, so the info buttons line up.
const TILE_TITLE_W: &str = "w-44 shrink-0";
/// The tile title plus the card's 1.5rem padding, so the heading's button
/// lines up with the first column of tiles.
const HEADING_W: &str = "w-[12.5rem] shrink-0";

#[component]
pub fn Operators() -> Element {
    rsx! {
        div { class: "flex flex-col gap-6",
            div {
                div { class: "flex items-center gap-2",
                    h1 { class: "{HEADING_W} text-2xl font-semibold", "Operators" }
                    InfoButton { title: "Operators", body: OPERATORS_INFO }
                }
                p { class: "text-sm text-base-content/70",
                    "Symbols that do something with the values on either side of them."
                }
            }
            div { class: "grid grid-cols-1 gap-4 sm:grid-cols-2 lg:grid-cols-3",
                for o in OPERATORS.iter() {
                    Tile { key: "{o.name}", o }
                }
            }
        }
    }
}

#[component]
fn Tile(o: &'static Operator) -> Element {
    let mut open = use_signal(|| false);
    rsx! {
        div { class: "card bg-base-100 shadow-sm",
            div { class: "card-body gap-3",
                div { class: "flex items-center gap-2",
                    h3 { class: "{TILE_TITLE_W} card-title", "{o.name}" }
                    if let Some(body) = info("Operators", o.name) {
                        InfoButton { title: "{o.name} operators", body }
                    }
                }
                p { class: "text-sm", "{o.about}" }
                button {
                    class: "link link-primary mt-auto self-start text-sm",
                    aria_label: "Examples of {o.name} operators in R code",
                    onclick: move |_| open.set(true),
                    "Examples in R code"
                }
                if open() {
                    InfoModal {
                        title: "{o.name} operators: examples in R code",
                        onclose: move |_| open.set(false),
                        p { class: "mb-4 text-sm text-base-content/80",
                            "Each example shows the code, then what R prints back. Type the code in the Console to try it; later examples use names made in earlier ones."
                        }
                        ExampleList { list: o.examples }
                    }
                }
            }
        }
    }
}
