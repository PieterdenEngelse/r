//! Graphics: R's plots, for beginners, as tiles. Each tile: a title, one
//! plain sentence, and an info button whose text lives in tile_info.rs
//! under ("Graphics", title).
use crate::app::Route;
use crate::components::InfoButton;
use crate::pages::datatype_topic::slug;
use crate::pages::graphics_examples::PlotExampleLink;
use crate::pages::tile_info::info;
use dioxus::prelude::*;
use dioxus_router::Link;

/// One tile: a kind of plot and one plain sentence.
#[derive(PartialEq)]
struct Chart {
    title: &'static str,
    about: &'static str,
}

const GRAPHICS_INFO: &str = r#"R was made for working with data, and drawing it is one of the things it does best. A plot often shows in a second what a table of numbers hides: a trend, a group that stands out, a value that is plainly wrong.

R comes with a set of plotting functions built in, called base graphics. plot() is the main one, and others such as hist(), barplot() and boxplot() each draw one kind of chart. One line of code is enough for a first look at your data.

The ggplot2 package is the other common way. It builds a plot from parts you add one by one, and gives a polished result with little effort. Many R users use base graphics for a quick look and ggplot2 for plots they show to others.

In RStudio every plot appears in the Plots pane, bottom right. Its arrows step back through earlier plots, Zoom opens a bigger window, and Export saves the plot as an image or a PDF.

Which chart to choose depends on your data and your question: how values change over time, how two measurements relate, how a group is split up, or how values are spread out. Each tile below says what its chart is for."#;

const CHARTS: &[Chart] = &[
    Chart {
        title: "Plot",
        about:
            "plot() is R's main drawing function; it picks a fitting chart for what you give it.",
    },
    Chart {
        title: "Line",
        about: "Points joined by lines, to show how a value changes over time.",
    },
    Chart {
        title: "Scatterplot",
        about: "One dot per row, to see how two measurements go together.",
    },
    Chart {
        title: "Pie charts",
        about: "A circle cut into slices, each slice a share of the whole.",
    },
    Chart {
        title: "Bars",
        about: "One bar per group, its height showing a count or an amount.",
    },
    Chart {
        title: "Histogram",
        about: "Bars that show how the values of one measurement are spread out.",
    },
    Chart {
        title: "Box plot",
        about: "A box that shows the middle, the spread and the odd values of a measurement.",
    },
    Chart {
        title: "Strip chart",
        about: "Every single value as a dot along one line.",
    },
    Chart {
        title: "ggplot2",
        about: "A popular package that builds a plot layer by layer.",
    },
];

/// Titles take a fixed width so every info button sits at the same
/// distance from the left. Wide enough for "Scatterplot".
const TILE_TITLE_W: &str = "w-40 shrink-0";

#[component]
pub fn Graphics() -> Element {
    rsx! {
        div { class: "flex flex-col gap-6",
            div {
                div { class: "flex items-center gap-2",
                    h1 { class: "text-2xl font-semibold", "Graphics" }
                    InfoButton { title: "Graphics", body: GRAPHICS_INFO }
                }
                p { class: "text-sm text-base-content/70",
                    "Charts that show your data: how it changes, how it is spread, how parts compare."
                }
            }
            div { class: "grid grid-cols-1 gap-4 sm:grid-cols-2 lg:grid-cols-3",
                for c in CHARTS.iter() {
                    Tile { key: "{c.title}", c }
                }
            }
        }
    }
}

#[component]
fn Tile(c: &'static Chart) -> Element {
    rsx! {
        div { class: "card bg-base-100 shadow-sm",
            div { class: "card-body gap-3",
                div { class: "flex items-center gap-2",
                    // The title opens the chart's own page (graphics_topic.rs).
                    Link {
                        class: "{TILE_TITLE_W} card-title link link-primary",
                        to: Route::GraphicsTopic {
                            topic: slug(c.title),
                        },
                        "{c.title}"
                    }
                    if let Some(body) = info("Graphics", c.title) {
                        InfoButton { title: c.title, body }
                    }
                }
                p { class: "text-sm", "{c.about}" }
                PlotExampleLink { page: "Graphics", tile: c.title }
            }
        }
    }
}
