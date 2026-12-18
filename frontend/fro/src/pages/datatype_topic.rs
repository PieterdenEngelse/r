//! One datatype's own page, reached from its tile title on Datatypes: a few
//! tiles about that type, each a name and one plain sentence.
use crate::app::Route;
use crate::components::InfoButton;
use crate::pages::datatypes::{term_for, TermText};
use crate::pages::tile_info::info;
use dioxus::prelude::*;
use dioxus_router::Link;

struct Topic {
    /// The tile title on Datatypes; its slug is the URL segment.
    name: &'static str,
    intro: &'static str,
    tiles: &'static [(&'static str, &'static str)],
}

const TOPICS: &[Topic] = &[
    Topic {
        name: "Logical",
        intro: "TRUE or FALSE. The answer to a question such as 5 > 3.",
        tiles: &[
            ("Comparing", "Ask R whether two values are equal, or which is bigger, and it answers TRUE or FALSE."),
            ("Combining", "& asks whether both answers are TRUE, | whether at least one is, and ! turns an answer around."),
            ("Counting", "sum() counts how many answers are TRUE, because R treats TRUE as 1 and FALSE as 0."),
        ],
    },
    Topic {
        name: "Integer",
        intro: "Whole numbers, such as 1, 2 and 3.",
        tiles: &[
            ("Writing one", "Put an L after a number to make it a whole number; without it R makes a double."),
            ("Sequences", "A colon between two numbers gives all the whole numbers from the first to the second."),
            ("Converting", "as.integer() turns a number into a whole number by dropping the decimals; it does not round."),
        ],
    },
    Topic {
        name: "Double",
        intro: "Numbers with or without decimals, such as 3.5 or 10.",
        tiles: &[
            ("Decimals", "Write decimals with a point, never with a comma."),
            ("Rounding", "round() rounds a number to as many decimals as you ask."),
            ("Special values", "Dividing by zero gives Inf, infinity, and a sum with no answer gives NaN, \"not a number\"."),
        ],
    },
    Topic {
        name: "Character",
        intro: "Text, written between quotes.",
        tiles: &[
            ("Quotes", "Double and single quotes mean the same; pick one style and keep to it."),
            ("Joining", "paste() glues pieces of text together into one."),
            ("Length", "nchar() counts the characters in a text."),
        ],
    },
    Topic {
        name: "Vector",
        intro: "A row of values that all have the same type.",
        tiles: &[
            ("Making one", "c() puts values together in one vector."),
            ("Picking values", "Square brackets pick a value by its position; R starts counting at 1."),
            ("Maths on every value", "Multiply a vector by 2 and every value in it doubles at once."),
        ],
    },
    Topic {
        name: "List",
        intro: "A container that can hold values of different types together.",
        tiles: &[
            ("Making one", "list() holds values of different kinds together, such as a name and an age."),
            ("Taking a value out", "The dollar sign takes a part out of a list by its name."),
            ("One or two brackets", "One pair of brackets gives a shorter list; two pairs give the value itself."),
        ],
    },
    Topic {
        name: "Matrix",
        intro: "A table of rows and columns in which every value has the same type.",
        tiles: &[
            ("Making one", "matrix() folds a row of values into rows and columns."),
            ("Picking values", "Square brackets take a row and a column, in that order."),
            ("Size", "dim() gives the number of rows and columns."),
        ],
    },
    Topic {
        name: "Array",
        intro: "Like a matrix, but with more than two dimensions.",
        tiles: &[
            ("Making one", "array() lays values out in rows, columns and layers."),
            ("Picking values", "Square brackets take a row, a column and a layer, in that order."),
            ("When you need one", "Rarely at the start; for a table of data, a data frame is what you want."),
        ],
    },
    Topic {
        name: "Factor",
        intro: "Categories, such as small, medium and large.",
        tiles: &[
            ("Making one", "factor() turns text such as small, medium and large into categories."),
            ("Levels", "levels() lists the categories, in alphabetical order unless you set your own."),
            ("Counting", "table() counts how often each category appears."),
        ],
    },
    Topic {
        name: "Data frame",
        intro: "A table in which each column can have its own type.",
        tiles: &[
            ("Making one", "data.frame() puts columns of equal length side by side into a table."),
            ("One column", "The dollar sign picks a column by its name."),
            ("A first look", "head() shows the first rows, and summary() sums up each column."),
            ("From a file", "read.csv() loads a spreadsheet saved as CSV."),
        ],
    },
];

/// URL segment for a tile title: "Data frame" -> "data-frame".
pub fn slug(name: &str) -> String {
    name.to_lowercase().replace(' ', "-")
}

#[component]
pub fn DatatypeTopic(topic: String) -> Element {
    let back = rsx! {
        Link { class: "link link-primary text-sm", to: Route::Datatypes {}, "← All datatypes" }
    };
    let Some(t) = TOPICS.iter().find(|t| slug(t.name) == topic) else {
        return rsx! {
            div { class: "flex flex-col gap-3",
                {back}
                p { class: "text-sm", "No datatype called \"{topic}\"." }
            }
        };
    };
    rsx! {
        div { class: "flex flex-col gap-6",
            div { class: "flex flex-col gap-1",
                {back}
                h1 { class: "text-2xl font-semibold", "{t.name}" }
                // Colour, not opacity: opacity would trap the term's modal
                // under the tiles below.
                p { class: "text-sm text-base-content/70",
                    TermText { text: t.intro, term: term_for(t.name) }
                }
            }
            div { class: "grid grid-cols-1 gap-4 sm:grid-cols-2 lg:grid-cols-3",
                for (name , about) in t.tiles.iter() {
                    div { key: "{name}", class: "card bg-base-100 shadow-sm",
                        div { class: "card-body gap-3",
                            div { class: "flex items-center gap-2",
                                h2 { class: "card-title", "{name}" }
                                if let Some(body) = info(t.name, name) {
                                    InfoButton { title: "{name}", body }
                                }
                            }
                            p { class: "text-sm", "{about}" }
                        }
                    }
                }
            }
        }
    }
}
