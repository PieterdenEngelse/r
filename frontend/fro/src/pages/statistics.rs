//! Statistics: describing numbers with R's built-in functions, as tiles,
//! using the mtcars data set that comes with R. Each tile: a name, one
//! plain sentence, an info button (text in tile_info.rs) and "Examples in
//! R code" - every output there is what R really prints; check it in R
//! after changing one.
use crate::app::Route;
use crate::components::{InfoButton, InfoModal, INFO_PARA_CLASS};
use crate::pages::dataset::DatasetTiles;
use crate::pages::examples::{Example, ExampleList, ExampleNote};
use crate::pages::tile_info::info;
use dioxus::prelude::*;
use dioxus_router::Link;

#[derive(PartialEq)]
struct Topic {
    name: &'static str,
    about: &'static str,
    examples: &'static [Example],
}

const STATISTICS_INFO: &str = r#"Statistics turns a long list of numbers into a few numbers that describe it: where its middle is, how spread out it is, and how it moves together with another list.

R was made for statistics, and everything on this page is built in. Each function takes a vector of numbers, usually one column of a data frame, and gives one answer back.

The examples use mtcars, a small data set that comes with R: 32 car models with 11 measurements each. Because it is always there, you can type every example in the Console as it is.

Start every analysis by looking at the data, with head(), str() and summary(), before working anything out. A wrong type or a typing mistake in the data gives wrong statistics, and you only notice it if you look."#;

const TOPICS: &[Topic] = &[
    Topic {
        name: "Intro",
        about: "Describe many numbers in a few: their middle and their spread.",
        examples: &[
            ("The average of some scores.", "scores <- c(4, 7, 7, 8, 10)\nmean(scores)", "[1] 7.2"),
            (
                "summary(): smallest, quartiles, median, mean and largest at once.",
                "summary(scores)",
                "   Min. 1st Qu.  Median    Mean 3rd Qu.    Max. \n    4.0     7.0     7.0     7.2     8.0    10.0 ",
            ),
            (
                "The same for a column of a data set: miles per gallon of 32 cars.",
                "summary(mtcars$mpg)",
                "   Min. 1st Qu.  Median    Mean 3rd Qu.    Max. \n  10.40   15.43   19.20   20.09   22.80   33.90 ",
            ),
        ],
    },
    Topic {
        name: "Data set",
        about: "A table of data; R comes with several to practise on.",
        examples: &[
            ("mtcars has 32 rows and 11 columns.", "dim(mtcars)", "[1] 32 11"),
            (
                "The column names.",
                "names(mtcars)",
                " [1] \"mpg\"  \"cyl\"  \"disp\" \"hp\"   \"drat\" \"wt\"   \"qsec\" \"vs\"   \"am\"   \"gear\"\n[11] \"carb\"",
            ),
            (
                "The first three rows of three columns; the car names are row names.",
                "head(mtcars[, c(\"mpg\", \"cyl\", \"hp\")], 3)",
                "               mpg cyl  hp\nMazda RX4     21.0   6 110\nMazda RX4 Wag 21.0   6 110\nDatsun 710    22.8   4  93",
            ),
            ("Read what every column means.", "?mtcars", ""),
        ],
    },
    Topic {
        name: "Max and min",
        about: "The largest and the smallest value.",
        examples: &[
            ("The most and the least horsepower.", "max(mtcars$hp)\nmin(mtcars$hp)", "[1] 335\n[1] 52"),
            ("Both at once.", "range(mtcars$hp)", "[1]  52 335"),
            ("Which row holds the largest value.", "which.max(mtcars$hp)", "[1] 31"),
            (
                "The name of that car.",
                "rownames(mtcars)[which.max(mtcars$hp)]",
                "[1] \"Maserati Bora\"",
            ),
        ],
    },
    Topic {
        name: "Mean, median, mode",
        about: "Three ways to say where the middle is.",
        examples: &[
            ("The average weight.", "mean(mtcars$wt)", "[1] 3.21725"),
            ("The middle weight.", "median(mtcars$wt)", "[1] 3.325"),
            (
                "One very large value pulls the mean, not the median.",
                "mean(c(20, 22, 25, 200))\nmedian(c(20, 22, 25, 200))",
                "[1] 66.75\n[1] 23.5",
            ),
            ("Count each number of cylinders.", "table(mtcars$cyl)", "\n 4  6  8 \n11  7 14 "),
            ("The mode: the most common one.", "names(which.max(table(mtcars$cyl)))", "[1] \"8\""),
        ],
    },
    Topic {
        name: "Percentiles",
        about: "The value below which a given share of the values lies.",
        examples: &[
            (
                "The smallest, the three quartiles and the largest.",
                "quantile(mtcars$wt)",
                "     0%     25%     50%     75%    100% \n1.51300 2.58125 3.32500 3.61000 5.42400 ",
            ),
            ("75 percent of the cars weigh less than this.", "quantile(mtcars$wt, 0.75)", " 75% \n3.61 "),
            (
                "The 10th and the 90th percentile.",
                "quantile(mtcars$wt, c(0.1, 0.9))",
                "   10%    90% \n1.9555 4.0475 ",
            ),
        ],
    },
    Topic {
        name: "Standard deviation",
        about: "How far the values typically lie from the mean.",
        examples: &[
            ("All values the same: no spread.", "sd(c(5, 5, 5))", "[1] 0"),
            ("These lie about 4 from their mean of 5.", "sd(c(1, 5, 9))", "[1] 4"),
            ("The spread of the weights.", "sd(mtcars$wt)", "[1] 0.9784574"),
        ],
    },
    Topic {
        name: "Variance",
        about: "The standard deviation squared: another measure of spread.",
        examples: &[
            ("4 squared.", "var(c(1, 5, 9))", "[1] 16"),
            ("The variance of the weights.", "var(mtcars$wt)", "[1] 0.957379"),
            ("The same as the standard deviation squared.", "sd(mtcars$wt)^2", "[1] 0.957379"),
        ],
    },
    Topic {
        name: "Correlation",
        about: "How strongly two measurements go up and down together.",
        examples: &[
            ("Heavier cars go less far on a gallon: strongly negative.", "cor(mtcars$wt, mtcars$mpg)", "[1] -0.8676594"),
            ("More horsepower, fewer miles per gallon.", "cor(mtcars$hp, mtcars$mpg)", "[1] -0.7761684"),
            (
                "Every column against every other, rounded to two decimals.",
                "round(cor(mtcars[, c(\"mpg\", \"wt\", \"hp\")]), 2)",
                "      mpg    wt    hp\nmpg  1.00 -0.87 -0.78\nwt  -0.87  1.00  0.66\nhp  -0.78  0.66  1.00",
            ),
        ],
    },
];

/// Wide enough for "Standard deviation" on one line, so the info buttons line up.
const TILE_TITLE_W: &str = "w-52 shrink-0";
/// The tile title plus the card's 1.5rem padding, so the heading's button
/// lines up with the first column of tiles.
const HEADING_W: &str = "w-[14.5rem] shrink-0";

#[component]
pub fn Statistics() -> Element {
    rsx! {
        div { class: "flex flex-col gap-6",
            div {
                div { class: "flex items-center gap-2",
                    h1 { class: "{HEADING_W} text-2xl font-semibold", "Statistics" }
                    InfoButton { title: "Statistics", body: STATISTICS_INFO }
                }
                p { class: "text-sm text-base-content/70",
                    "Describe a set of numbers in a few numbers: its middle, its spread, and how it moves with another."
                }
            }
            div { class: "grid grid-cols-1 gap-4 sm:grid-cols-2 lg:grid-cols-3",
                for o in TOPICS.iter() {
                    Tile { key: "{o.name}", o }
                }
            }
        }
    }
}

#[component]
fn Tile(o: &'static Topic) -> Element {
    let mut open = use_signal(|| false);
    rsx! {
        div { class: "card bg-base-100 shadow-sm",
            div { class: "card-body gap-3",
                div { class: "flex items-center gap-2",
                    // The title opens the topic's own page (StatisticsTopic).
                    Link {
                        class: "{TILE_TITLE_W} card-title link link-primary",
                        to: Route::StatisticsTopic {
                            topic: slug(o.name),
                        },
                        "{o.name}"
                    }
                    if let Some(body) = info("Statistics", o.name) {
                        InfoButton { title: o.name, body }
                    }
                }
                p { class: "text-sm", "{o.about}" }
                button {
                    class: "link link-primary mt-auto self-start text-sm",
                    aria_label: "Examples of {o.name} in R code",
                    onclick: move |_| open.set(true),
                    "Examples in R code"
                }
                if open() {
                    InfoModal {
                        title: "{o.name}: examples in R code",
                        onclose: move |_| open.set(false),
                        p { class: "mb-4 text-sm text-base-content/80",
                            "Each example shows the code, then what R prints back. Type the code in the Console to try it; mtcars is built into R, so it is always there."
                        }
                        ExampleList { list: o.examples }
                    }
                }
            }
        }
    }
}

/// Info buttons on a topic page's examples, explaining what the answer
/// means. Every number checked in R.
fn notes(name: &str) -> &'static [ExampleNote] {
    match name {
        "Standard deviation" => &[(
            "The spread of the weights.",
            r#"mtcars$wt is the wt column of mtcars: the weight of each of the 32 cars, in thousands of pounds. So 3.2 means 3,200 pounds.

sd() gives 0.98: the weights typically lie about 0.98 thousand pounds, some 980 pounds or 440 kilos, from the average weight of 3.22.

Read it together with the mean. One standard deviation below and above the average runs from about 2.24 to 4.20. 23 of the 32 cars, about two thirds, fall in that band, which is what you would expect for data shaped roughly like a bell.

Is 0.98 a lot? Compared with an average of 3.22, yes: the lightest car weighs 1.5 and the heaviest 5.4, so these cars differ a great deal in weight. A standard deviation is only big or small next to the mean and the unit of what you measured."#,
        )],
        _ => &[],
    }
}

/// The address part for a topic: "Mean, median, mode" -> "mean-median-mode".
fn slug(name: &str) -> String {
    name.to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .collect::<Vec<_>>()
        .join("-")
}

/// One statistics topic on a page of its own: the full explanation and
/// all its examples, laid out side by side.
#[component]
pub fn StatisticsTopic(topic: String) -> Element {
    let back = rsx! {
        Link { class: "link link-primary text-sm", to: Route::Statistics {}, "← All statistics" }
    };
    let Some(t) = TOPICS.iter().find(|t| slug(t.name) == topic) else {
        return rsx! {
            div { class: "flex flex-col gap-3",
                {back}
                p { class: "text-sm", "No statistics topic called \"{topic}\"." }
            }
        };
    };
    let body = info("Statistics", t.name).unwrap_or_default();
    rsx! {
        div { class: "flex flex-col gap-6",
            div { class: "flex flex-col gap-1",
                {back}
                h1 { class: "text-2xl font-semibold", "{t.name}" }
                p { class: "text-sm text-base-content/70", "{t.about}" }
            }
            if t.name == "Data set" {
                DatasetTiles {}
            }
            section { class: "card bg-base-100 shadow-sm",
                div { class: "card-body gap-3",
                    h2 { class: "card-title", "What it is" }
                    div { class: "gap-8 lg:columns-2",
                        for (i , para) in body.split("\n\n").enumerate() {
                            p { key: "{i}", class: INFO_PARA_CLASS, "{para}" }
                        }
                    }
                }
            }
            section { class: "card bg-base-100 shadow-sm",
                div { class: "card-body gap-3",
                    h2 { class: "card-title", "Examples in R code" }
                    p { class: "text-sm text-base-content/70",
                        "Each example shows the code, then what R prints back. mtcars is built into R, so you can type them in the Console as they are."
                    }
                    div { class: "grid grid-cols-1 gap-4 md:grid-cols-2 xl:grid-cols-3",
                        ExampleList { list: t.examples, boards: true, notes: notes(t.name) }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slugs_are_plain() {
        assert_eq!(slug("Mean, median, mode"), "mean-median-mode");
        assert_eq!(slug("Standard deviation"), "standard-deviation");
    }
}
