//! "Examples in R code" on every Datatypes tile: a modal of small worked
//! examples, each a plain sentence, the code, and what R prints back.
//!
//! One of two places in the app that show code, with the Conversion modals
//! (CLAUDE.md: tiles and other info
//! texts never do). Every output here is what R really prints; check it in
//! R after changing an example.
use crate::components::{InfoButton, InfoModal};
use dioxus::prelude::*;

/// A plain sentence, the code, and what R prints ("" when it prints
/// nothing). Tuples, so each list is a constant.
/// An explanation of one example: (the example's sentence, the text).
pub(crate) type ExampleNote = (&'static str, &'static str);

pub(crate) type Example = (&'static str, &'static str, &'static str);

fn examples(name: &str) -> Option<&'static [Example]> {
    Some(match name {
        "Logical" => &[
            ("Compare two numbers.", "5 > 3", "[1] TRUE"),
            (
                "Ask the same question about every value in a vector.",
                "ages <- c(12, 25, 40, 17)\nages >= 18",
                "[1] FALSE  TRUE  TRUE FALSE",
            ),
            ("Count the TRUE answers.", "sum(ages >= 18)", "[1] 2"),
            (
                "Combine two questions with & (and).",
                "ages > 15 & ages < 30",
                "[1] FALSE  TRUE FALSE  TRUE",
            ),
            (
                "Keep only the values where the answer is TRUE.",
                "ages[ages >= 18]",
                "[1] 25 40",
            ),
        ],
        "Integer" => &[
            (
                "Ask for a whole number with an L.",
                "x <- 5L\ntypeof(x)",
                "[1] \"integer\"",
            ),
            ("Without the L, R makes a double.", "typeof(5)", "[1] \"double\""),
            ("A colon makes whole numbers in a row.", "1:6", "[1] 1 2 3 4 5 6"),
            ("as.integer() cuts off the decimals.", "as.integer(3.9)", "[1] 3"),
            ("round() rounds instead.", "round(3.9)", "[1] 4"),
        ],
        "Double" => &[
            ("Every number you type is a double.", "typeof(3.5)", "[1] \"double\""),
            ("Sums work as on a calculator.", "(2 + 3) * 4 / 2", "[1] 10"),
            ("Round to two decimals.", "round(3.14159, 2)", "[1] 3.14"),
            ("Dividing by zero gives infinity.", "1 / 0", "[1] Inf"),
            (
                "Decimals are stored almost exactly, so compare them with all.equal().",
                "0.1 + 0.2 == 0.3\nall.equal(0.1 + 0.2, 0.3)",
                "[1] FALSE\n[1] TRUE",
            ),
        ],
        "Character" => &[
            ("Text goes between quotes.", "name <- \"Ann\"\nname", "[1] \"Ann\""),
            ("Join texts with paste().", "paste(\"Hello\", name)", "[1] \"Hello Ann\""),
            (
                "Count the characters, the space included.",
                "nchar(\"hello world\")",
                "[1] 11",
            ),
            ("Change to capitals.", "toupper(name)", "[1] \"ANN\""),
            (
                "A number in quotes is text, so R cannot add to it.",
                "\"5\" + 1",
                "Error in \"5\" + 1 : non-numeric argument to binary operator",
            ),
            ("Turn it back into a number first.", "as.numeric(\"5\") + 1", "[1] 6"),
        ],
        "Vector" => &[
            ("Make a vector with c().", "ages <- c(23, 31, 27)\nages", "[1] 23 31 27"),
            ("Count the values.", "length(ages)", "[1] 3"),
            ("Pick the second value.", "ages[2]", "[1] 31"),
            ("Do a sum on every value at once.", "ages + 1", "[1] 24 32 28"),
            ("Get one number from the whole vector.", "mean(ages)", "[1] 27"),
            (
                "Mixing numbers and text turns everything into text.",
                "c(1, \"two\")",
                "[1] \"1\"   \"two\"",
            ),
        ],
        "List" => &[
            (
                "Make a list with named parts of different types.",
                "person <- list(name = \"Ann\", age = 30, scores = c(8, 7, 9))\nstr(person)",
                "List of 3\n $ name  : chr \"Ann\"\n $ age   : num 30\n $ scores: num [1:3] 8 7 9",
            ),
            ("Take a part out by its name.", "person$name", "[1] \"Ann\""),
            (
                "Two pairs of brackets give the value itself.",
                "person[[\"scores\"]]",
                "[1] 8 7 9",
            ),
            (
                "One pair gives a smaller list.",
                "person[\"age\"]",
                "$age\n[1] 30",
            ),
            ("Count the parts.", "length(person)", "[1] 3"),
        ],
        "Matrix" => &[
            (
                "Fold six values into two rows. R fills column by column.",
                "m <- matrix(1:6, nrow = 2)\nm",
                "     [,1] [,2] [,3]\n[1,]    1    3    5\n[2,]    2    4    6",
            ),
            ("The value in row 1, column 2.", "m[1, 2]", "[1] 3"),
            ("The whole second column.", "m[, 2]", "[1] 3 4"),
            ("Rows, then columns.", "dim(m)", "[1] 2 3"),
            (
                "A sum on every value at once.",
                "m * 10",
                "     [,1] [,2] [,3]\n[1,]   10   30   50\n[2,]   20   40   60",
            ),
        ],
        "Array" => &[
            (
                "Twelve values in 2 rows, 3 columns and 2 layers.",
                "a <- array(1:12, dim = c(2, 3, 2))\ndim(a)",
                "[1] 2 3 2",
            ),
            ("Row 1, column 2, layer 2.", "a[1, 2, 2]", "[1] 9"),
            (
                "The whole first layer, as a matrix.",
                "a[, , 1]",
                "     [,1] [,2] [,3]\n[1,]    1    3    5\n[2,]    2    4    6",
            ),
            ("All values together.", "length(a)", "[1] 12"),
        ],
        "Factor" => &[
            (
                "Turn text into groups.",
                "sizes <- factor(c(\"small\", \"large\", \"small\", \"medium\"))\nsizes",
                "[1] small  large  small  medium\nLevels: large medium small",
            ),
            (
                "Set your own order instead of alphabetical.",
                "sizes <- factor(sizes, levels = c(\"small\", \"medium\", \"large\"))\nlevels(sizes)",
                "[1] \"small\"  \"medium\" \"large\"",
            ),
            (
                "Count the values in each group.",
                "table(sizes)",
                "sizes\n small medium  large \n     2      1      1 ",
            ),
            (
                "A value that is not one of the groups becomes NA.",
                "sizes[2] <- \"huge\"",
                "Warning message:\nIn `[<-.factor`(`*tmp*`, 2, value = \"huge\") :\n  invalid factor level, NA generated",
            ),
        ],
        "Data frame" => &[
            (
                "Make a table from named columns of equal length.",
                "people <- data.frame(\n  name = c(\"Ann\", \"Bob\", \"Cas\"),\n  age  = c(30, 25, 41)\n)\npeople",
                "  name age\n1  Ann  30\n2  Bob  25\n3  Cas  41",
            ),
            ("Take out one column, as a vector.", "people$age", "[1] 30 25 41"),
            ("The average of a column.", "mean(people$age)", "[1] 32"),
            (
                "Keep the rows where the age is over 26.",
                "people[people$age > 26, ]",
                "  name age\n1  Ann  30\n3  Cas  41",
            ),
            (
                "An overview of the columns and their types.",
                "str(people)",
                "'data.frame':  3 obs. of  2 variables:\n $ name: chr  \"Ann\" \"Bob\" \"Cas\"\n $ age : num  30 25 41",
            ),
            (
                "Read a table from a CSV file in your working folder.",
                "people <- read.csv(\"people.csv\")",
                "",
            ),
        ],
        _ => return None,
    })
}

/// The tile's "Examples in R code" link and its modal. Nothing for a
/// datatype without examples.
#[component]
pub fn ExamplesLink(name: &'static str) -> Element {
    let mut open = use_signal(|| false);
    let Some(list) = examples(name) else {
        return rsx! {};
    };
    rsx! {
        button {
            class: "link link-primary self-start text-sm",
            aria_label: "Examples of {name} in R code",
            onclick: move |_| open.set(true),
            "Examples in R code"
        }
        if open() {
            InfoModal {
                title: "{name}: examples in R code",
                long: true,
                onclose: move |_| open.set(false),
                p { class: "mb-4 text-sm text-base-content/80",
                    "Each example shows the code, then what R prints back. Type the code in the Console to try it; later examples use names made in earlier ones."
                }
                ExampleList { list }
            }
        }
    }
}

/// Worked examples, each a sentence, the code, and what R prints - also
/// used by the Conversion modals (conversion.rs).
/// `boards` draws each example in its own bordered box, for laying them
/// side by side in a grid. `notes` gives an example an info button that
/// explains it, keyed by the example's sentence.
#[component]
pub(crate) fn ExampleList(
    list: &'static [Example],
    #[props(default)] boards: bool,
    #[props(default)] notes: &'static [ExampleNote],
) -> Element {
    let item = if boards {
        "break-inside-avoid rounded-box border border-base-300 p-4"
    } else {
        "mb-4 break-inside-avoid"
    };
    rsx! {
        for (i , (says , code , output)) in list.iter().enumerate() {
            div { key: "{i}", class: item,
                // The note's button sits inline, right after the sentence's
                // last word, not pushed to the box's far edge.
                p { class: "mb-1 text-sm",
                    "{says}"
                    if let Some((_, note)) = notes.iter().find(|(s, _)| s == says) {
                        span { class: "ml-2 inline-block align-middle",
                            InfoButton { title: "{says}", body: *note }
                        }
                    }
                }
                pre { class: "overflow-x-auto rounded bg-base-200 px-3 py-2 font-mono text-xs",
                    code { "{code}" }
                }
                if !output.is_empty() {
                    pre { class: "mt-1 overflow-x-auto border-l-2 border-base-300 px-3 py-1 font-mono text-xs text-base-content/70",
                        "{output}"
                    }
                }
            }
        }
    }
}
