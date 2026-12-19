//! Tiles for the Statistics "Data set" page (about mtcars), each a name
//! and one plain sentence, and the page each tile name links to.
use crate::app::Route;
use crate::components::{InfoButton, InfoModal};
use crate::pages::datatype_topic::slug;
use crate::pages::tile_info::info;
use dioxus::prelude::*;
use dioxus_router::Link;

/// One tile on the Data set page.
struct Tile {
    name: &'static str,
    about: &'static str,
}

const TILES: &[Tile] = &[Tile {
    name: "Make a variable of the Dataset",
    about: "Store mtcars under a name of your own, and work on that copy.",
}];

/// The tiles shown on the Statistics "Data set" page, below its
/// explanation (statistics.rs). Each name links to its own page.
#[component]
pub fn DatasetTiles() -> Element {
    rsx! {
        div { class: "grid grid-cols-1 gap-4 sm:grid-cols-2 lg:grid-cols-3",
            for t in TILES.iter() {
                div { key: "{t.name}", class: "card bg-base-100 shadow-sm",
                    div { class: "card-body gap-3",
                        div { class: "flex items-center gap-2",
                            Link {
                                class: "card-title link link-primary",
                                to: Route::DatasetTopic {
                                    topic: slug(t.name),
                                },
                                "{t.name}"
                            }
                            if let Some(body) = info("Dataset", t.name) {
                                InfoButton { title: t.name, body }
                            }
                        }
                        p { class: "text-sm", "{t.about}" }
                    }
                }
            }
        }
    }
}

const H2: &str = "mt-2 text-xl font-semibold";
const P: &str = "text-sm leading-relaxed";
const UL: &str = "list-disc pl-6 text-sm leading-relaxed";
const CODE: &str = "font-mono";
const PRE: &str = "overflow-x-auto rounded bg-base-200 px-3 py-2 font-mono text-xs";

/// A Data set tile's own page.
#[component]
pub fn DatasetTopic(topic: String) -> Element {
    let back = rsx! {
        Link {
            class: "link link-primary text-sm",
            to: Route::StatisticsTopic {
                topic: "data-set".to_string(),
            },
            "← Data set"
        }
    };
    if topic != slug(TILES[0].name) {
        return rsx! {
            div { class: "flex flex-col gap-3",
                {back}
                p { class: "text-sm", "No page called \"{topic}\"." }
            }
        };
    }
    rsx! {
        article { class: "flex max-w-5xl flex-col gap-3",
            {back}
            CommandsLink {}
            h1 { class: "text-2xl font-semibold",
                "Why assign "
                code { class: CODE, "mtcars" }
                " to a new variable?"
            }

            h2 { class: H2, "1. Clearer, more descriptive naming" }
            p { class: P,
                code { class: CODE, "mtcars" }
                " is an abbreviation. By assigning it to "
                code { class: CODE, "Data_Cars" }
                ", you get a name that clearly signals \"this is a dataset\" and reads more naturally in code. This is especially useful when:"
            }
            ul { class: UL,
                li {
                    "You have "
                    strong { "multiple datasets" }
                    " in one script (e.g., "
                    code { class: CODE, "Data_Cars" }
                    ", "
                    code { class: CODE, "Data_Flowers" }
                    ", "
                    code { class: CODE, "Data_Sales" }
                    ") — consistent naming keeps them distinguishable."
                }
                li {
                    "You're "
                    strong { "sharing code" }
                    " with others (or your future self) who may not know what "
                    code { class: CODE, "mtcars" }
                    " stands for."
                }
            }

            h2 { class: H2, "2. You can modify it without touching the original" }
            p { class: P,
                "This is the "
                strong { "most important practical reason" }
                ". R's "
                code { class: CODE, "mtcars" }
                " is a built-in dataset. If you change it directly, R does not change the built-in one: it quietly makes your own copy, also called "
                code { class: CODE, "mtcars" }
                ", in your workspace, and from then on every line that says "
                code { class: CODE, "mtcars" }
                " gets your changed version. That is easy to forget. "
                code { class: CODE, "rm(mtcars)" }
                " removes your copy and brings the original back. By working on a copy with a name of its own:"
            }
            pre { class: PRE,
                code {
                    "Data_Cars <- mtcars\nData_Cars$new_col <- Data_Cars$mpg * 2   # safe: original mtcars is untouched"
                }
            }
            p { class: P,
                "If you instead did "
                code { class: CODE, "mtcars$new_col <- ..." }
                ", you'd get a changed "
                code { class: CODE, "mtcars" }
                " in your session that hides the original."
            }

            h2 { class: H2, "3. Follows a common teaching/script convention" }
            p { class: P, "In tutorials and textbooks, this pattern is used to:" }
            ul { class: UL,
                li {
                    "Keep the "
                    strong { "original data pristine" }
                    " as a reference"
                }
                li {
                    "Signal that all subsequent operations act on "
                    em { "your working copy" }
                }
                li {
                    "Make scripts easier to adapt later (swap out "
                    code { class: CODE, "mtcars" }
                    " for your own CSV, keep the rest of the code the same)"
                }
            }

            h2 { class: H2, "4. A minor caveat" }
            p { class: P,
                code { class: CODE, "Data_Cars <- mtcars" }
                " does "
                strong { "not" }
                " make a deep copy — R uses copy-on-modify. So it's cheap (no memory duplication) until you actually change something. It's purely organizational, not a performance concern."
            }

            h2 { class: H2, "Bottom line" }
            p { class: P,
                "The line is "
                strong { "optional" }
                " — "
                code { class: CODE, "mtcars" }
                " works fine directly. But assigning it to a sensibly named variable is good practice for "
                strong { "safety, readability, and script portability" }
                ", especially in teaching examples where the reader is meant to imagine swapping in their own data."
            }
        }
    }
}

/// One command in the "Commands on variable" modal: what it does, the
/// code, and what R prints (empty when it prints nothing here). Every
/// output is checked against real R.
#[derive(PartialEq)]
struct Command {
    title: &'static str,
    says: &'static str,
    code: &'static str,
    output: &'static str,
}

const COMMANDS: &[Command] = &[
    Command {
        title: "Help",
        says: "Use the question mark (?) to get information about the mtcars data set:",
        code: "# Use the question mark to get information about the data set\n\n?mtcars",
        output: "",
    },
    Command {
        title: "Get Information",
        says: "Use the dim() function to find the dimensions of the data set, and the names() function to view the names of the variables:",
        code: "Data_Cars <- mtcars # create a variable of the mtcars data set for better organization\n\n# Use dim() to find the dimension of the data set\ndim(Data_Cars)\n\n# Use names() to find the names of the variables from the data set\nnames(Data_Cars)",
        output: "[1] 32 11\n [1] \"mpg\"  \"cyl\"  \"disp\" \"hp\"   \"drat\" \"wt\"   \"qsec\" \"vs\"   \"am\"   \"gear\"\n[11] \"carb\"",
    },
    Command {
        title: "One variable",
        says: "If you want to print all values that belong to a variable, access the data frame by using the $ sign, and the name of the variable (for example cyl (cylinders)):",
        code: "Data_Cars <- mtcars\n\nData_Cars$cyl",
        output: " [1] 6 6 4 6 8 6 8 4 4 6 6 8 8 8 8 8 8 4 4 4 4 8 8 8 8 4 4 4 8 6 8 4",
    },
    Command {
        title: "Sort",
        says: "To sort the values, use the sort() function:",
        code: "Data_Cars <- mtcars\n\nsort(Data_Cars$cyl)",
        output: " [1] 4 4 4 4 4 4 4 4 4 4 4 6 6 6 6 6 6 6 8 8 8 8 8 8 8 8 8 8 8 8 8 8",
    },
    Command {
        title: "Summary",
        says: "Use the summary() function to get a statistical summary of the data:",
        code: "Data_Cars <- mtcars\n\nsummary(Data_Cars)",
        output: SUMMARY_OUTPUT,
    },
];

const SUMMARY_OUTPUT: &str = "      mpg             cyl             disp             hp       
 Min.   :10.40   Min.   :4.000   Min.   : 71.1   Min.   : 52.0  
 1st Qu.:15.43   1st Qu.:4.000   1st Qu.:120.8   1st Qu.: 96.5  
 Median :19.20   Median :6.000   Median :196.3   Median :123.0  
 Mean   :20.09   Mean   :6.188   Mean   :230.7   Mean   :146.7  
 3rd Qu.:22.80   3rd Qu.:8.000   3rd Qu.:326.0   3rd Qu.:180.0  
 Max.   :33.90   Max.   :8.000   Max.   :472.0   Max.   :335.0  
      drat             wt             qsec             vs        
 Min.   :2.760   Min.   :1.513   Min.   :14.50   Min.   :0.0000  
 1st Qu.:3.080   1st Qu.:2.581   1st Qu.:16.89   1st Qu.:0.0000  
 Median :3.695   Median :3.325   Median :17.71   Median :0.0000  
 Mean   :3.597   Mean   :3.217   Mean   :17.85   Mean   :0.4375  
 3rd Qu.:3.920   3rd Qu.:3.610   3rd Qu.:18.90   3rd Qu.:1.0000  
 Max.   :4.930   Max.   :5.424   Max.   :22.90   Max.   :1.0000  
       am              gear            carb      
 Min.   :0.0000   Min.   :3.000   Min.   :1.000  
 1st Qu.:0.0000   1st Qu.:3.000   1st Qu.:2.000  
 Median :0.0000   Median :4.000   Median :2.000  
 Mean   :0.4062   Mean   :3.688   Mean   :2.812  
 3rd Qu.:1.0000   3rd Qu.:4.000   3rd Qu.:4.000  
 Max.   :1.0000   Max.   :5.000   Max.   :8.000  ";

/// The six numbers summary() gives per variable, shown under its example.
const SUMMARY_NUMBERS: &[&str] = &[
    "Min (the minimum value in the data)",
    "The 1st quartile (25th percentile)",
    "Median (the middle value - 50th percentile)",
    "Mean (the average value)",
    "The 3rd quartile (75th percentile)",
    "Max (the maximum value in the data)",
];

const OUT: &str =
    "overflow-x-auto border-l-2 border-base-300 px-3 py-1 font-mono text-xs text-base-content/70";

/// "Commands on variable": a link that opens a modal with the first
/// commands to run on Data_Cars, each with its code and what R prints.
#[component]
fn CommandsLink() -> Element {
    let mut open = use_signal(|| false);
    rsx! {
        button {
            class: "link link-primary self-start text-sm",
            onclick: move |_| open.set(true),
            "Commands on variable"
        }
        if open() {
            InfoModal {
                title: "Commands on variable",
                wide: true,
                onclose: move |_| open.set(false),
                // Three fixed columns - help and dimensions, one variable and
                // sorting, summary - so it all fits unscrolled.
                div { class: "grid grid-cols-1 gap-6 lg:grid-cols-3",
                    for col in [&COMMANDS[0..2], &COMMANDS[2..4], &COMMANDS[4..]] {
                        div { class: "flex min-w-0 flex-col gap-5",
                            for c in col.iter() {
                                CommandBlock { key: "{c.title}", c }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// One command in the modal: heading, sentence, code, and what R prints.
#[component]
fn CommandBlock(c: &'static Command) -> Element {
    rsx! {
        section { class: "flex flex-col gap-2",
            h3 { class: "text-lg font-semibold", "{c.title}" }
            p { class: P, "{c.says}" }
            // Code wraps (long comments); R's output keeps its own line breaks.
            pre { class: "{PRE} whitespace-pre-wrap", code { "{c.code}" } }
            if !c.output.is_empty() {
                p { class: "text-sm text-base-content/70", "Result:" }
                pre { class: OUT, "{c.output}" }
            }
            if c.title == "Summary" {
                p { class: P,
                    "Do not worry if you do not understand the output numbers. You will master them shortly."
                }
                p { class: P, "The summary() function returns six statistical numbers for each variable:" }
                ul { class: "{UL} columns-2 gap-6",
                    for (i , n) in SUMMARY_NUMBERS.iter().enumerate() {
                        li { key: "{i}", "{n}" }
                    }
                }
            }
        }
    }
}
