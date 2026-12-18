//! Functions: the handful of R's named commands a beginner needs first,
//! as tiles in groups. Each tile: the name, one plain sentence, an info
//! button (text in tile_info.rs) and "Examples in R code" - every output
//! there is what R really prints; check it in R after changing one.
use crate::components::{InfoButton, InfoModal, INFO_PARA_CLASS};
use crate::pages::examples::{Example, ExampleList};
use crate::pages::tile_info::info;
use dioxus::prelude::*;

/// One tile: a function, one plain sentence, and its examples.
#[derive(PartialEq)]
struct Function {
    name: &'static str,
    about: &'static str,
    examples: &'static [Example],
}

/// A group of tiles under one heading.
#[derive(PartialEq)]
struct Group {
    title: &'static str,
    blurb: &'static str,
    info: &'static str,
    items: &'static [Function],
}

const FUNCTIONS_INFO: &str = r#"A function is a named command that does one job. You write its name, then round brackets, and put what it should work on between the brackets: mean() of some numbers gives their average, sum() adds them up.

What goes between the brackets is called an argument. Some functions take one, some take several, separated by commas, and many have arguments you can leave out because they have a sensible default. You can name an argument, such as na.rm, so it is clear what it means.

A function gives a result back. R prints it, or you can store it under a name with the arrow and use it later. Most functions never change what you give them: they give a new result, and the original stays as it was.

R comes with hundreds of functions, and packages add thousands more. You only need a handful to start: the ones on this page. Type a question mark before a function's name in the Console, such as ?mean, to read its help page."#;

const GROUPS: &[Group] = &[
    Group {
        title: "Looking at data",
        blurb: "See what you have before you work with it.",
        info: r#"These functions only look: they show you something about your data and never change it. Use them all the time, and especially right after you read data from a file.

str() and summary() give an overview, head() shows the first few values, and length() counts them. Together they answer the first questions about any data: what is in it, what type is each part, how much is there, and does anything look wrong?"#,
        items: &[
            Function {
                name: "str()",
                about: "A short overview: the type and the first values of each part.",
                examples: &[
                    (
                        "Every column: its name, type and first values.",
                        DATA_STR,
                        "'data.frame':\t3 obs. of  2 variables:\n $ name: chr  \"Ann\" \"Bob\" \"Cas\"\n $ age : num  30 25 41",
                    ),
                    ("A vector: its type, its length and its values.", "str(c(1.5, 2, 8))", " num [1:3] 1.5 2 8"),
                ],
            },
            Function {
                name: "summary()",
                about: "The smallest, largest, average and middle value.",
                examples: &[
                    (
                        "A few numbers that describe a vector.",
                        "summary(c(3, 7, 8, 10))",
                        "   Min. 1st Qu.  Median    Mean 3rd Qu.    Max. \n    3.0     6.0     7.5     7.0     8.5    10.0 ",
                    ),
                    (
                        "Every column of a data frame.",
                        "people <- data.frame(name = c(\"Ann\", \"Bob\", \"Cas\"), age = c(30, 25, 41))\nsummary(people)",
                        "     name                age      \n Length:3           Min.   :25.0  \n Class :character   1st Qu.:27.5  \n Mode  :character   Median :30.0  \n                    Mean   :32.0  \n                    3rd Qu.:35.5  \n                    Max.   :41.0  ",
                    ),
                ],
            },
            Function {
                name: "head()",
                about: "The first few values or rows.",
                examples: &[
                    ("The first six.", "head(1:20)", "[1] 1 2 3 4 5 6"),
                    ("Or as many as you ask for.", "head(1:20, 3)", "[1] 1 2 3"),
                    ("tail() shows the last ones.", "tail(1:20, 3)", "[1] 18 19 20"),
                    ("The first rows of a table.", "people <- data.frame(name = c(\"Ann\", \"Bob\", \"Cas\"), age = c(30, 25, 41))\nhead(people, 2)", "  name age\n1  Ann  30\n2  Bob  25"),
                ],
            },
            Function {
                name: "length()",
                about: "How many values something holds.",
                examples: &[
                    ("Three values.", "length(c(5, 8, 2))", "[1] 3"),
                    ("A text is one value, however long.", "length(\"hello\")", "[1] 1"),
                    (
                        "A data frame: length() counts columns, nrow() rows.",
                        "people <- data.frame(name = c(\"Ann\", \"Bob\", \"Cas\"), age = c(30, 25, 41))\nlength(people)\nnrow(people)",
                        "[1] 2\n[1] 3",
                    ),
                ],
            },
        ],
    },
    Group {
        title: "Numbers",
        blurb: "Add up, average, round and compare.",
        info: r#"The everyday calculations on a set of numbers. Each takes a vector and gives back one number (round() gives back one per value).

They share one habit: when a value is missing (NA), the answer is NA, because R cannot know the result of a sum with an unknown in it. Set the argument na.rm to TRUE to leave the missing values out. Check first how many are missing, so you know what you are leaving out."#,
        items: &[
            Function {
                name: "sum()",
                about: "Adds up all the values.",
                examples: &[
                    ("Add up.", "sum(c(4, 5, 6))", "[1] 15"),
                    ("One missing value makes the total unknown.", "sum(c(4, NA, 6))", "[1] NA"),
                    ("Leave missing values out with na.rm.", "sum(c(4, NA, 6), na.rm = TRUE)", "[1] 10"),
                    ("Count the TRUE answers.", "sum(c(12, 25, 40) >= 18)", "[1] 2"),
                ],
            },
            Function {
                name: "mean()",
                about: "The average of the values.",
                examples: &[
                    ("The average.", "mean(c(2, 4, 9))", "[1] 5"),
                    ("Missing values: NA, unless na.rm is TRUE.", "mean(c(2, NA, 9))\nmean(c(2, NA, 9), na.rm = TRUE)", "[1] NA\n[1] 5.5"),
                    ("One large value pulls the average up; the median is not.", "mean(c(2, 4, 90))\nmedian(c(2, 4, 90))", "[1] 32\n[1] 4"),
                ],
            },
            Function {
                name: "round()",
                about: "Rounds to whole numbers, or to a number of decimals.",
                examples: &[
                    ("To a whole number.", "round(3.7)", "[1] 4"),
                    ("To two decimals.", "round(3.14159, 2)", "[1] 3.14"),
                    ("Exactly halfway goes to the even number.", "round(2.5)\nround(3.5)", "[1] 2\n[1] 4"),
                ],
            },
            Function {
                name: "max()",
                about: "The largest value; min() gives the smallest.",
                examples: &[
                    ("Largest and smallest.", "max(c(4, 9, 2))\nmin(c(4, 9, 2))", "[1] 9\n[1] 2"),
                    ("Both at once.", "range(c(4, 9, 2))", "[1] 2 9"),
                    ("Missing values, as with sum().", "max(c(4, NA, 2), na.rm = TRUE)", "[1] 4"),
                    ("Text is compared alphabetically.", "max(\"apple\", \"banana\")", "[1] \"banana\""),
                ],
            },
        ],
    },
    Group {
        title: "Text",
        blurb: "Join, count and change pieces of text.",
        info: r#"Functions for character values. Like the number functions, they work on a whole vector at once: give them several texts and you get one result per text.

They never change the text you give them; they give back a new one. Store the result under a name if you want to keep it."#,
        items: &[
            Function {
                name: "paste()",
                about: "Joins pieces of text into one.",
                examples: &[
                    ("With a space in between.", "paste(\"Hello\", \"Ann\")", "[1] \"Hello Ann\""),
                    ("sep sets what goes in between.", "paste(\"2026\", \"12\", \"18\", sep = \"-\")", "[1] \"2026-12-18\""),
                    ("paste0() puts nothing in between.", "paste0(\"file\", 1:3, \".csv\")", "[1] \"file1.csv\" \"file2.csv\" \"file3.csv\""),
                    ("One result per value.", "paste(\"Hello\", c(\"Ann\", \"Bob\"))", "[1] \"Hello Ann\" \"Hello Bob\""),
                ],
            },
            Function {
                name: "nchar()",
                about: "Counts the characters in a text.",
                examples: &[
                    ("Letters.", "nchar(\"hello\")", "[1] 5"),
                    ("The space counts too.", "nchar(\"hello world\")", "[1] 11"),
                    ("One count per text.", "nchar(c(\"Ann\", \"Bob\", \"Cas\"))", "[1] 3 3 3"),
                ],
            },
            Function {
                name: "toupper()",
                about: "Turns text into capitals; tolower() into small letters.",
                examples: &[
                    ("Capitals.", "toupper(\"ann\")", "[1] \"ANN\""),
                    ("Small letters.", "tolower(\"ANN\")", "[1] \"ann\""),
                    ("A whole vector at once.", "toupper(c(\"yes\", \"No\"))", "[1] \"YES\" \"NO\" "),
                ],
            },
        ],
    },
    Group {
        title: "Making vectors",
        blurb: "Put values together, count up, repeat.",
        info: r#"Ways to make a vector without typing every value. c() puts values you already have together; seq() and rep() make rows of values by a rule.

What they make is an ordinary vector: you can store it under a name, use it as a column in a data frame, or hand it straight to another function."#,
        items: &[
            Function {
                name: "c()",
                about: "Puts values together into a vector.",
                examples: &[
                    ("Three numbers.", "c(1, 2, 3)", "[1] 1 2 3"),
                    ("Add a value to a vector.", "x <- c(1, 2, 3)\nc(x, 4)", "[1] 1 2 3 4"),
                    ("Numbers and text: everything becomes text.", "c(1, \"a\")", "[1] \"1\" \"a\""),
                    ("Nothing at all.", "c()", "NULL"),
                ],
            },
            Function {
                name: "seq()",
                about: "Numbers that go up in equal steps.",
                examples: &[
                    ("From 1 to 10 in steps of 2.", "seq(1, 10, by = 2)", "[1] 1 3 5 7 9"),
                    ("Decimal steps.", "seq(0, 1, by = 0.25)", "[1] 0.00 0.25 0.50 0.75 1.00"),
                    ("Four numbers, evenly spread.", "seq(1, 10, length.out = 4)", "[1]  1  4  7 10"),
                    ("The colon: whole numbers going up by one.", "1:5", "[1] 1 2 3 4 5"),
                ],
            },
            Function {
                name: "rep()",
                about: "Repeats values.",
                examples: &[
                    ("One value, three times.", "rep(\"a\", 3)", "[1] \"a\" \"a\" \"a\""),
                    ("The whole vector, three times.", "rep(c(1, 2), times = 3)", "[1] 1 2 1 2 1 2"),
                    ("Each value, twice.", "rep(c(1, 2), each = 2)", "[1] 1 1 2 2"),
                ],
            },
        ],
    },
];

/// The "Formals and body" card (claude-09's, restored): what a function
/// you make yourself is made of.
const PARTS_INFO: &str = r#"Every function you make yourself has two parts that R keeps apart: the formals and the body.

The formals are the arguments listed between the round brackets after the word function: the names of the inputs, and for some of them a default value. An argument without a default must be given each time you call the function. An argument with a default can be left out, and R then uses the default.

The body is the code between the curly brackets: what the function does with those inputs. The value of the last line is the result the function gives back.

formals() shows the first part and body() the second. You rarely need them in daily work, but they show what a function is: a list of inputs plus a piece of code. A function you did not write, such as one from a package, has the same two parts; args() shows its arguments in a short form.

A common beginner mistake is to forget the curly brackets around a body of more than one line, or to expect a value made inside the body to exist afterwards. It does not: names made in the body live only while the function runs."#;

/// Behind the "formals" link in the card's sentence.
const FORMALS_INFO: &str = r#"The formals are the inputs a function asks for: the names written between the round brackets right after the word function. They are also called the function's arguments.

Each formal is a name the body uses for a value it does not know yet. When you call the function, the values you give are put into those names, and the body runs with them.

A formal can have a default: a value written after an equals sign, which R uses when you give nothing for it. A formal without a default must be given every time, or R stops with an error saying the argument is missing.

Values you give without a name go to the formals in order, left to right: the first value to the first formal, the second to the second. Values you give with a name, such as rate set to 0.09, go to that formal wherever they stand. Naming them makes a call easier to read and protects you from mixing up the order.

The word formals comes from formal arguments: the names in the definition, as opposed to the actual values you pass when you call it. formals() shows them for any function you made."#;

const PARTS_EXAMPLES: &[Example] = &[
    (
        "Make a function that adds tax to a price. Its formals are price and rate; its body is the line between the curly brackets.",
        "add_tax <- function(price, rate = 0.21) {\n  price * (1 + rate)\n}",
        "",
    ),
    (
        "Values given without a name go to the formals in order, left to right. In add(2), 2 is the first value and a the first formal, so a gets 2. Nothing is given for b, so it uses its default, 1. The body then works out 2 + 1.",
        "add <- function(a, b = 1) {\n  a + b\n}\nadd(2)",
        "[1] 3",
    ),
];

/// The str() example: makes a small table, then looks at it.
const DATA_STR: &str = concat!(
    r#"people <- data.frame(name = c("Ann", "Bob", "Cas"), age = c(30, 25, 41))"#,
    "\nstr(people)"
);

/// Width of a tile's title, so the info buttons line up down each column.
const TILE_TITLE_W: &str = "w-40 shrink-0";
/// The tile title plus the card's 1.5rem padding, so heading buttons line
/// up with the first column of tiles.
const HEADING_W: &str = "w-[11.5rem] shrink-0";

#[component]
pub fn Functions() -> Element {
    rsx! {
        div { class: "flex flex-col gap-6",
            div { class: "flex items-center gap-2",
                h1 { class: "{HEADING_W} text-2xl font-semibold", "Functions" }
                InfoButton { title: "Functions", body: FUNCTIONS_INFO }
            }
            section { class: "card bg-base-100 shadow-sm",
                div { class: "card-body gap-3",
                    div { class: "flex items-center gap-2",
                        h2 { class: "card-title", "Formals and body" }
                        InfoButton { title: "Formals and body", body: PARTS_INFO }
                    }
                    p { class: INFO_PARA_CLASS,
                        "A function has two parts: the "
                        InfoButton { title: "Formals", body: FORMALS_INFO, label: "formals" }
                        ", the inputs it takes, and the body, the code it runs on them."
                    }
                    // Two boards side by side, stacked on a narrow screen.
                    div { class: "grid grid-cols-1 gap-4 md:grid-cols-2",
                        ExampleList { list: PARTS_EXAMPLES, boards: true }
                    }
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
            div { class: "grid grid-cols-1 gap-4 sm:grid-cols-2 lg:grid-cols-4",
                for f in g.items.iter() {
                    Tile { key: "{f.name}", f }
                }
            }
        }
    }
}

#[component]
fn Tile(f: &'static Function) -> Element {
    let mut open = use_signal(|| false);
    rsx! {
        div { class: "card bg-base-100 shadow-sm",
            div { class: "card-body gap-3",
                div { class: "flex items-center gap-2",
                    h3 { class: "{TILE_TITLE_W} card-title font-mono", "{f.name}" }
                    if let Some(body) = info("Functions", f.name) {
                        InfoButton { title: f.name, body }
                    }
                }
                p { class: "text-sm", "{f.about}" }
                button {
                    class: "link link-primary mt-auto self-start text-sm",
                    aria_label: "Examples of {f.name} in R code",
                    onclick: move |_| open.set(true),
                    "Examples in R code"
                }
                if open() {
                    InfoModal {
                        title: "{f.name}: examples in R code",
                        onclose: move |_| open.set(false),
                        p { class: "mb-4 text-sm text-base-content/80",
                            "Each example shows the code, then what R prints back. Type the code in the Console to try it; later examples use names made in earlier ones."
                        }
                        ExampleList { list: f.examples }
                    }
                }
            }
        }
    }
}
