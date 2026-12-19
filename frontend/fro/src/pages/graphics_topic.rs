//! One chart's own page, reached from its tile title on Graphics: a few
//! tiles about that chart, each a name and one plain sentence. Info texts
//! live in tile_info.rs under (chart title, tile name).
use crate::app::Route;
use crate::components::{InfoButton, Term};
use crate::pages::datatype_topic::slug;
use crate::pages::geoms::GeomList;
use crate::pages::graphics_examples::PlotExampleLink;
use crate::pages::scatter_functions::{has_page, has_page_slug, ScatterFunctions};
use crate::pages::stat_pages;
use crate::pages::tile_info::info;
use dioxus::prelude::*;
use dioxus_router::Link;

pub(crate) struct Topic {
    /// The tile title on Graphics; its slug is the URL segment.
    pub(crate) name: &'static str,
    /// The sentence from the Graphics tile, repeated as the page's intro.
    pub(crate) intro: &'static str,
    pub(crate) tiles: &'static [(&'static str, &'static str)],
}

pub(crate) const TOPICS: &[Topic] = &[
    Topic {
        name: "Plot",
        intro: "plot() is R's main drawing function; it picks a fitting chart for what you give it.",
        tiles: &[
            ("Titles and labels", "main gives the plot a title, and xlab and ylab name the two axes."),
            ("Colours and shapes", "col sets the colour, pch the shape of the dots, and cex their size."),
            ("Adding to a plot", "lines(), points(), abline() and legend() draw on top of the plot already there."),
        ],
    },
    Topic {
        name: "Line",
        intro: "Points joined by lines, to show how a value changes over time.",
        tiles: &[
            ("Drawing one", "plot() with type set to the letter l draws a line instead of dots."),
            ("More than one line", "lines() adds a second line to the same plot, and legend() says which is which."),
            ("Line styles", "lty makes a line dashed or dotted, and lwd makes it thicker."),
        ],
    },
    Topic {
        name: "Scatterplot",
        intro: "One dot per row, to see how two measurements go together.",
        tiles: &[
            ("Drawing one", "plot() with two columns of numbers puts one along the bottom and one up the side."),
            ("Showing groups", "Colour the dots by a group, so you can see whether the groups lie apart."),
            ("A trend line", "abline() with lm() draws the straight line that fits the cloud best."),
            ("Functions", "The ggplot2 functions that make a scatter plot, and the ones you can add to it."),
        ],
    },
    Topic {
        name: "Pie charts",
        intro: "A circle cut into slices, each slice a share of the whole.",
        tiles: &[
            ("Drawing one", "pie() takes a set of numbers and a label for each slice."),
            ("Percentages", "Put each slice's share in its label, so readers need not guess from the angles."),
            ("Bars instead", "A bar chart shows the same numbers and is easier to compare."),
        ],
    },
    Topic {
        name: "Bars",
        intro: "One bar per group, its height showing a count or an amount.",
        tiles: &[
            ("Counting groups", "barplot() of table() draws one bar per group, as tall as the number of values in it."),
            ("Two groupings", "With beside set to TRUE, bars for a second grouping stand next to each other."),
            ("Lying down", "horiz lays the bars on their side, which leaves room for long labels."),
        ],
    },
    Topic {
        name: "Histogram",
        intro: "Bars that show how the values of one measurement are spread out.",
        tiles: &[
            ("Drawing one", "hist() of a column of numbers counts how many values fall in each step."),
            ("Number of bars", "breaks asks for more or fewer bars; try a few to see the real shape."),
            ("Reading the shape", "Where the bars are highest, and whether one side runs out further, tells you most."),
        ],
    },
    Topic {
        name: "Box plot",
        intro: "A box that shows the middle, the spread and the odd values of a measurement.",
        tiles: &[
            ("Reading the box", "The line is the middle value, and the box holds the middle half of all values."),
            ("Comparing groups", "Split a measurement by a group, and boxplot() draws one box per group."),
            ("Odd values", "Dots beyond the whiskers are values far from the rest; check them."),
        ],
    },
    Topic {
        name: "Strip chart",
        intro: "Every single value as a dot along one line.",
        tiles: &[
            ("Drawing one", "stripchart() of a column of numbers draws a dot for every value."),
            ("Overlapping dots", "method set to jitter or stack keeps equal values from hiding each other."),
            ("On a box plot", "With add set to TRUE, the dots are drawn on top of a box plot."),
        ],
    },
    Topic {
        name: "ggplot2",
        intro: "A popular package that builds a plot layer by layer.",
        tiles: &[
            ("Getting started", "Install the package once, then load it with library() in every session."),
            ("The three parts", "Data, aes() to say which column goes where, and a geom_ layer that draws."),
            ("Adding layers", "Join more layers with a plus sign: titles, colours, or one small panel per group."),
            ("Statistical Functions", "Functions that work something out from your data before it is drawn: counts, averages, curves and trend lines."),
        ],
    },
];

#[component]
pub fn GraphicsTopic(topic: String) -> Element {
    let back = rsx! {
        Link { class: "link link-primary text-sm", to: Route::Graphics {}, "← All graphics" }
    };
    let Some(t) = TOPICS.iter().find(|t| slug(t.name) == topic) else {
        return rsx! {
            div { class: "flex flex-col gap-3",
                {back}
                p { class: "text-sm", "No chart called \"{topic}\"." }
            }
        };
    };
    rsx! {
        div { class: "flex flex-col gap-6",
            div { class: "flex flex-col gap-1",
                {back}
                div { class: "flex items-center gap-2",
                    h1 { class: "text-2xl font-semibold", "{t.name}" }
                    if let Some(body) = info("Graphics", t.name) {
                        InfoButton { title: t.name, body }
                    }
                }
                p { class: "text-sm text-base-content/70", "{t.intro}" }
                if t.name == "ggplot2" {
                    div { class: "mt-2 text-sm",
                        p { "In ggplot2, you build a graph in layers, with a + sign between each layer:" }
                        ul { class: "mt-1 list-disc pl-6",
                            li {
                                span { class: "font-mono", "ggplot()" }
                                " sets the data, and "
                                span { class: "font-mono", "aes()" }
                                " tells which columns go on the x-axis and the y-axis."
                            }
                            li {
                                "A "
                                span { class: "font-mono", "geom_" }
                                " function tells how to draw the data: as points, bars, lines, and so on."
                            }
                        }
                    }
                }
            }
            div { class: "grid grid-cols-1 gap-4 sm:grid-cols-2 lg:grid-cols-3",
                for (name , about) in t.tiles.iter() {
                    div { key: "{name}", class: "card bg-base-100 shadow-sm",
                        div { class: "card-body gap-3",
                            div { class: "flex items-center gap-2",
                                // A tile with a page of its own links to it.
                                if subtopic(t.name, name).is_some() || has_page(t.name, name) {
                                    Link {
                                        class: "card-title link link-primary",
                                        to: Route::GraphicsTile {
                                            topic: slug(t.name),
                                            tile: slug(name),
                                        },
                                        "{name}"
                                    }
                                } else {
                                    h2 { class: "card-title", "{name}" }
                                }
                                if let Some(body) = info(t.name, name) {
                                    InfoButton { title: "{name}", body }
                                }
                            }
                            p { class: "text-sm",
                                TermsText { text: about, terms: terms(t.name, name) }
                            }
                            PlotExampleLink { page: t.name, tile: *name }
                        }
                    }
                }
            }
        }
    }
}

// ---- Words that open their own explanation, and tiles with their own page ----

/// Words in a tile's sentence that open their own explanation, by chart
/// and tile name. Kept apart from `tiles` so its tuple stays as it is
/// (graphics_examples.rs loops over it).
fn terms(page: &str, tile: &str) -> &'static [Term] {
    match (page, tile) {
        ("ggplot2", "The three parts") => &[AES_TERM, GEOM_TERM],
        _ => &[],
    }
}

/// `text` with each term's first whole use drawn as a link to its modal.
#[component]
fn TermsText(text: &'static str, terms: &'static [Term]) -> Element {
    let mut runs: Vec<(&'static str, Option<&'static Term>)> = Vec::new();
    let mut rest = text;
    let mut left: Vec<&'static Term> = terms.iter().collect();
    while let Some((at, i)) = left
        .iter()
        .enumerate()
        .filter_map(|(i, t)| rest.find(t.phrase).map(|at| (at, i)))
        .min()
    {
        let t = left.remove(i);
        runs.push((&rest[..at], None));
        runs.push((t.phrase, Some(t)));
        rest = &rest[at + t.phrase.len()..];
    }
    runs.push((rest, None));
    rsx! {
        for (i , (s , t)) in runs.into_iter().enumerate() {
            if let Some(t) = t {
                if t.phrase == GEOM_TERM.phrase {
                    // The geom_ layer modal also lists every main geom_ function (geoms.rs).
                    InfoButton { key: "{i}", title: t.title, body: t.body, label: t.phrase, wide: true,
                        GeomList {}
                    }
                } else {
                    InfoButton { key: "{i}", title: t.title, body: t.body, label: t.phrase }
                }
            } else {
                span { key: "{i}", "{s}" }
            }
        }
    }
}

/// A chart-page tile that has a page of its own, reached from its name.
pub(crate) struct Subtopic {
    pub(crate) page: &'static str,
    pub(crate) tile: &'static str,
    pub(crate) tiles: &'static [(&'static str, &'static str)],
    /// Group headings: (index of the first tile under it, heading).
    pub(crate) headings: &'static [(usize, &'static str)],
    /// More text after the tile's sentence at the top of this page only
    /// (the tile itself stays one sentence). Empty for none.
    pub(crate) more: &'static str,
}

pub(crate) const SUBTOPICS: &[Subtopic] = &[
    Subtopic {
        page: "ggplot2",
        tile: "Getting started",
        tiles: &[
            ("Installing", "install.packages() downloads ggplot2 once onto your computer."),
            ("Loading", "library() makes its functions ready, once in every R session."),
            ("The tidyverse", "A set of packages that includes ggplot2 and tools to read and tidy data."),
        ],
        headings: &[],
        more: "",
    },
    Subtopic {
        page: "ggplot2",
        tile: "The three parts",
        tiles: &[
            ("Data", "A data frame with one row per observation, given to ggplot()."),
            ("Mapping with aes()", "Says which column goes along the bottom, which up the side, and which sets the colour."),
            ("Drawing with geoms", "A geom_ function draws the data: dots, lines, bars or boxes."),
        ],
        headings: &[],
        more: "",
    },
    Subtopic {
        page: "ggplot2",
        tile: "Adding layers",
        tiles: &[
            ("Titles", "labs() sets the title, the axis names and the legend titles."),
            ("Themes", "theme_minimal() and the other themes change the whole look at once."),
            ("Panels per group", "facet_wrap() draws one small plot per group, all on the same scale."),
            ("Saving", "ggsave() saves a plot as an image file."),
        ],
        headings: &[],
        more: "",
    },
    Subtopic {
        page: "ggplot2",
        tile: "Statistical Functions",
        tiles: &[
            ("stat_count()", "Counts frequencies by unique values, corresponding to geom_bar()"),
            ("stat_bin()", "Bins continuous variables and counts frequencies, corresponding to geom_histogram()"),
            ("stat_bin2d() / stat_binhex()", "Two-dimensional binning, corresponding to geom_bin2d() / geom_hex()"),
            ("stat_sum()", "Counts at overlapping points, corresponding to geom_count()"),
            ("stat_density()", "Kernel density estimation, corresponding to geom_density()"),
            ("stat_ydensity()", "Density estimation for violin plots, corresponding to geom_violin()"),
            ("stat_boxplot()", "Computes five-number summary for boxplots, corresponding to geom_boxplot()"),
            ("stat_ecdf()", "Empirical cumulative distribution function"),
            ("stat_qq()", "Quantile-quantile plot calculations"),
            ("stat_qq_line()", "The reference line for a Q-Q plot, drawn with stat_qq()"),
            ("stat_summary()", "Summarizes y-values at each distinct x-value (such as mean, standard deviation)"),
            ("stat_summary_bin()", "Summarizes y-values in bins of x, such as the mean of each bin"),
            ("stat_summary_2d()", "Summarizes a third value in squares of a grid, such as the mean price"),
            ("stat_summary_hex()", "Summarizes a third value in hexagons, such as the mean price"),
            ("stat_smooth()", "Adds smoothed trend lines (lm, loess, gam, etc.), corresponding to geom_smooth()"),
            ("stat_quantile()", "Quantile regression lines, corresponding to geom_quantile()"),
            ("stat_density_2d()", "Two-dimensional density as contour lines, corresponding to geom_density_2d()"),
            ("stat_density_2d_filled()", "Two-dimensional density as filled bands, corresponding to geom_density_2d_filled()"),
            ("stat_contour()", "Contour lines, corresponding to geom_contour()"),
            ("stat_contour_filled()", "Filled bands between contour lines, corresponding to geom_contour_filled()"),
            ("stat_ellipse()", "Confidence ellipse"),
            ("stat_function()", "Computes y-values from a custom function of x, corresponding to geom_function()"),
            ("stat_connect()", "Joins points with steps or straight lines, in the order of x"),
            ("stat_align()", "Lines up the x positions of groups so stacked areas fit, corresponding to geom_area()"),
            ("stat_sf()", "Prepares map shapes for drawing, corresponding to geom_sf()"),
            ("stat_sf_coordinates()", "One point inside each map shape, for dots or labels on a map"),
            ("stat_identity()", "Identity transformation (no calculation, uses raw data)"),
            ("stat_unique()", "Removes repeated rows, so each spot is drawn once"),
            ("stat_manual()", "Applies a function you write to the data of each group"),
        ],
        headings: &[
            (0, "Counting"),
            (4, "Spread of the values"),
            (10, "Summaries"),
            (14, "Trend lines"),
            (16, "Contours and ovals"),
            (21, "Curves and paths"),
            (24, "Maps"),
            (26, "Raw data and your own"),
        ],
        more: "Usually just use geom_*(), because it's more intuitive and readable; only consider stat_*() when you need to explicitly control statistical transformations, or when you want to use a non-default geom to display the results of a statistical transformation.",
    },
];

/// The page key in tile_info.rs for the tiles on a tile's own page.
pub(crate) fn subtopic_key(page: &str, tile: &str) -> String {
    format!("{page}: {tile}")
}

/// The sentence of tile `sub` on the page of chart tile `tile` - for a
/// page one level further down that repeats it (stat_pages.rs).
pub(crate) fn sub_tile_about(page: &str, tile: &str, sub: &str) -> Option<&'static str> {
    subtopic(page, tile)?
        .tiles
        .iter()
        .find(|(n, _)| *n == sub)
        .map(|(_, a)| *a)
}

pub(crate) fn subtopic(page: &str, tile: &str) -> Option<&'static Subtopic> {
    SUBTOPICS.iter().find(|s| s.page == page && s.tile == tile)
}

/// A chart-page tile's own page: its sentence, then a few tiles.
#[component]
pub fn GraphicsTile(topic: String, tile: String) -> Element {
    // The scatter plot's Functions page is tables, not tiles: its own file.
    if has_page_slug(&topic, &tile) {
        return rsx! {
            ScatterFunctions {}
        };
    }
    let found = TOPICS.iter().find(|t| slug(t.name) == topic).and_then(|t| {
        let (name, about) = t.tiles.iter().find(|(n, _)| slug(n) == tile)?;
        Some((t, *name, *about, subtopic(t.name, name)?))
    });
    let Some((t, name, about, s)) = found else {
        return rsx! {
            div { class: "flex flex-col gap-3",
                Link { class: "link link-primary text-sm", to: Route::Graphics {}, "← All graphics" }
                p { class: "text-sm", "No page called \"{topic}/{tile}\"." }
            }
        };
    };
    let key = subtopic_key(t.name, name);
    rsx! {
        div { class: "flex flex-col gap-6",
            div { class: "flex flex-col gap-1",
                Link {
                    class: "link link-primary text-sm",
                    to: Route::GraphicsTopic {
                        topic: slug(t.name),
                    },
                    "← {t.name}"
                }
                div { class: "flex items-center gap-2",
                    h1 { class: "text-2xl font-semibold", "{name}" }
                    if let Some(body) = info(t.name, name) {
                        InfoButton { title: name, body }
                    }
                }
                p { class: "text-sm text-base-content/70",
                    TermsText { text: about, terms: terms(t.name, name) }
                    if !s.more.is_empty() {
                        " {s.more}"
                    }
                }
            }
            // One heading over the whole list, the groups indented under it
            // (pde, 2026-12-19); each function's own page shows it too.
            if t.name == stat_pages::PAGE && name == stat_pages::TILE {
                stat_pages::StatList { current: None }
            } else {
            div { class: "grid grid-cols-1 gap-4 sm:grid-cols-2 lg:grid-cols-3",
                for (i , (n , a)) in s.tiles.iter().enumerate() {
                    // display: contents, so the heading and the card are each a
                    // grid item, under one key.
                    div { key: "{n}", class: "contents",
                        if let Some((_, h)) = s.headings.iter().find(|(at, _)| *at == i) {
                            h2 { class: "col-span-full mt-2 text-xl font-semibold", "{h}" }
                        }
                        div { class: "card bg-base-100 shadow-sm",
                            div { class: "card-body gap-3",
                                div { class: "flex items-center gap-2",
                                    // A stat_ function with a page of its own links to it (stat_pages.rs).
                                    if t.name == stat_pages::PAGE && name == stat_pages::TILE
                                        && stat_pages::stat_page(n).is_some()
                                    {
                                        Link {
                                            class: "card-title link link-primary font-mono",
                                            to: Route::GraphicsStat {
                                                topic: slug(t.name),
                                                tile: slug(name),
                                                fun: stat_pages::fn_slug(n),
                                            },
                                            "{n}"
                                        }
                                    } else {
                                        h2 { class: "card-title", "{n}" }
                                    }
                                    if let Some(body) = info(&key, n) {
                                        InfoButton { title: "{n}", body }
                                    }
                                }
                                p { class: "text-sm", "{a}" }
                                PlotExampleLink { page: key.clone(), tile: *n }
                            }
                        }
                    }
                }
            }
            }
        }
    }
}

/// Words in the ggplot2 tiles that open their own explanation.
pub(crate) const AES_TERM: Term = Term {
    phrase: "aes()",
    title: "aes()",
    body: r#"aes() is short for aesthetics: the visible properties of what a plot draws, such as its position, colour, shape and size. Inside ggplot() it links those properties to columns of your data.

You write the property, an equals sign, and a column name without quotes: x for the column along the bottom, y for the column up the side, and optionally colour, fill, shape or size for a column that should decide those. ggplot2 then works out the scales by itself and draws a legend for anything other than position.

That is the key idea of ggplot2: you do not choose a colour for each dot, you say which column decides the colour, and ggplot2 does the rest.

A fixed look, the same for every dot, such as all dots blue or all dots size 3, does not belong inside aes(). Put it straight in the geom instead. Writing a fixed colour inside aes() makes ggplot2 treat it as a group, draw it in a colour of its own choosing, and add a legend for it.

aes() can go in ggplot(), where every layer uses it, or in one geom, where only that layer does."#,
};

pub(crate) const GEOM_TERM: Term = Term {
    phrase: "geom_ layer",
    title: "geom_ layer",
    body: r#"A geom, short for geometric object, is the thing a layer draws to show the data. Every function that draws one starts with geom_, followed by what it draws.

geom_point() draws dots, for a scatterplot. geom_line() joins the points with lines. geom_bar() counts the rows per group and draws a bar for each; geom_col() draws bars from numbers you already have. geom_histogram() and geom_boxplot() draw those charts, and geom_smooth() adds a trend line.

You add a geom to ggplot() with a plus sign. It uses the data and the aes() given to ggplot(), so switching from dots to lines means changing only the geom.

A plot can have several geoms, one on top of the other, drawn in the order you add them: for example geom_boxplot() and then geom_point() for dots on top of the boxes.

Without any geom, ggplot() draws only the empty axes and a grey background. That is a common surprise: the data and the mapping are there, but nothing has been told to draw them."#,
};
