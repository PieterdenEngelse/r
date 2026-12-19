//! One stat_ function's own page, reached from its tile name on the
//! ggplot2 "Statistical Functions" page (graphics_topic.rs): its sentence,
//! then three tiles - what it computes, its main arguments, and using it.
//! Info texts live in tile_info.rs under (`stat_key(name)`, tile).
use crate::app::Route;
use crate::components::InfoButton;
use crate::pages::datatype_topic::slug;
use crate::pages::graphics_examples::PlotExampleLink;
use crate::pages::graphics_topic::{subtopic, subtopic_key};
use crate::pages::tile_info::info;
use dioxus::prelude::*;
use dioxus_router::Link;

/// The chart and tile whose page lists the stat_ functions.
pub(crate) const PAGE: &str = "ggplot2";
pub(crate) const TILE: &str = "Statistical Functions";

/// The tile_info.rs page key for the tiles on a stat_ function's page.
pub(crate) fn stat_key(name: &str) -> String {
    format!("{PAGE}: {TILE}: {name}")
}

/// URL segment for a function name: "stat_bin2d() / stat_binhex()" ->
/// "stat-bin2d-stat-binhex". Brackets and slashes do not belong in a URL.
pub(crate) fn fn_slug(name: &str) -> String {
    name.split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .collect::<Vec<_>>()
        .join("-")
}

/// A stat_ function's page: the function as named on the Statistical
/// Functions page, and its three tiles (title, one sentence).
pub(crate) struct StatPage {
    pub(crate) name: &'static str,
    tiles: [(&'static str, &'static str); 3],
}

pub(crate) const STAT_PAGES: &[StatPage] = &[
    StatPage {
        name: "stat_bin()",
        tiles: [
            ("What it computes", "Splits one numeric column into equal steps and counts the values in each."),
            ("Main arguments", "bins sets how many steps, binwidth how wide each step is."),
            ("Using it", "geom_histogram() uses it for you; use stat_bin() to draw the counts another way."),
        ],
    },
    StatPage {
        name: "stat_count()",
        tiles: [
            ("What it computes", "Counts how many rows have each value of x, and each value's share."),
            ("Main arguments", "It needs only x; width sets how wide the bars are."),
            ("Using it", "geom_bar() uses it for you; after_stat(prop) shows shares instead of counts."),
        ],
    },
    StatPage {
        name: "stat_density()",
        tiles: [
            ("What it computes", "A smooth curve of where the values of one numeric column lie."),
            ("Main arguments", "adjust makes the curve smoother or more detailed; kernel sets its shape."),
            ("Using it", "geom_density() uses it for you; it can also draw the curve as a line or dots."),
        ],
    },
    StatPage {
        name: "stat_bin2d() / stat_binhex()",
        tiles: [
            ("What it computes", "Splits the plot into squares or hexagons and counts the points in each."),
            ("Main arguments", "bins sets how many squares or hexagons go across; 30 by default."),
            ("Using it", "For thousands of points that hide each other; today's names are stat_bin_2d() and stat_bin_hex()."),
        ],
    },
    StatPage {
        name: "stat_ydensity()",
        tiles: [
            ("What it computes", "A density curve of y for each group, which becomes the outline of a violin."),
            ("Main arguments", "scale decides how wide each violin is; trim cuts the tails at the data."),
            ("Using it", "geom_violin() uses it for you; you rarely call it by name."),
        ],
    },
    StatPage {
        name: "stat_summary()",
        tiles: [
            ("What it computes", "One summary per value of x, such as the mean, with a range around it."),
            ("Main arguments", "fun gives the middle value; fun.min and fun.max the ends of the range."),
            ("Using it", "Draws averages per group straight from the raw data, without working them out first."),
        ],
    },
    StatPage {
        name: "stat_smooth()",
        tiles: [
            ("What it computes", "A trend line through the points, with a band showing how sure it is."),
            ("Main arguments", "method chooses straight (lm) or curved (loess); se turns the band on or off."),
            ("Using it", "geom_smooth() uses it for you; name method and formula to keep it quiet."),
        ],
    },
    StatPage {
        name: "stat_quantile()",
        tiles: [
            ("What it computes", "Lines below which a given share of the points lie, such as a half."),
            ("Main arguments", "quantiles sets which lines: by default a quarter, a half and three quarters."),
            ("Using it", "Shows how the spread changes along x; it needs the quantreg package."),
        ],
    },
    StatPage {
        name: "stat_sum()",
        tiles: [
            ("What it computes", "Counts the points that land on exactly the same spot."),
            ("Main arguments", "It needs only x and y; the count is mapped to the size of the dot."),
            ("Using it", "geom_count() uses it for you, so stacked points show as bigger dots."),
        ],
    },
    StatPage {
        name: "stat_boxplot()",
        tiles: [
            ("What it computes", "The five numbers of a box plot, and the values that lie far out."),
            ("Main arguments", "coef sets how far the whiskers reach: 1.5 box-lengths by default."),
            ("Using it", "geom_boxplot() uses it for you; stat_boxplot(geom = \"errorbar\") adds whisker ends."),
        ],
    },
    StatPage {
        name: "stat_contour()",
        tiles: [
            ("What it computes", "Height lines through a grid of values, like the lines on a map."),
            ("Main arguments", "It needs x, y and z; bins or binwidth set how many lines."),
            ("Using it", "geom_contour() uses it for you; the data must be a complete grid."),
        ],
    },
    StatPage {
        name: "stat_function()",
        tiles: [
            ("What it computes", "Works out y from a function of x, at many points along the axis."),
            ("Main arguments", "fun is the function, args its extra settings, xlim the range of x."),
            ("Using it", "Draws a curve such as the normal bell over a histogram; geom_function() is the same."),
        ],
    },
    StatPage {
        name: "stat_qq()",
        tiles: [
            ("What it computes", "Pairs each sorted value with where it would lie if the data were normal."),
            ("Main arguments", "It needs sample in aes(); distribution sets what to compare against."),
            ("Using it", "Points on a straight line mean the data is close to normal; add stat_qq_line()."),
        ],
    },
    StatPage {
        name: "stat_ecdf()",
        tiles: [
            ("What it computes", "For every value, the share of the data that is at or below it."),
            ("Main arguments", "It needs only x; pad stretches the line to 0 and 1 at the ends."),
            ("Using it", "Compares whole groups at once, without choosing bins; drawn as steps."),
        ],
    },
    StatPage {
        name: "stat_ellipse()",
        tiles: [
            ("What it computes", "An oval around a cloud of points, holding most of them."),
            ("Main arguments", "level sets how much it holds, 95 percent by default; type sets how it is worked out."),
            ("Using it", "Map a group to colour, and each group gets its own oval."),
        ],
    },
    StatPage {
        name: "stat_identity()",
        tiles: [
            ("What it computes", "Nothing: the values are drawn exactly as they are in the data."),
            ("Main arguments", "None of its own: it passes the data straight to the geom."),
            ("Using it", "geom_point(), geom_line() and geom_col() use it already."),
        ],
    },
    StatPage {
        name: "stat_align()",
        tiles: [
            ("What it computes", "Works out every group at the same x positions, so groups can be stacked."),
            ("Main arguments", "None of its own: it needs x, y and a group, such as fill."),
            ("Using it", "geom_area() uses it for you; you rarely call it by name."),
        ],
    },
    StatPage {
        name: "stat_connect()",
        tiles: [
            ("What it computes", "The path between neighbouring points: steps, a straight line, or a shape of your own."),
            ("Main arguments", "connection sets the path: \"hv\", \"vh\", \"mid\" or \"linear\"."),
            ("Using it", "Like geom_step(), but it can draw with any geom, such as an area."),
        ],
    },
    StatPage {
        name: "stat_contour_filled()",
        tiles: [
            ("What it computes", "Bands between height lines on a grid, each band filled with its own colour."),
            ("Main arguments", "It needs x, y and z; bins, binwidth or breaks set the bands."),
            ("Using it", "geom_contour_filled() uses it for you; the data must be a complete grid."),
        ],
    },
    StatPage {
        name: "stat_density_2d()",
        tiles: [
            ("What it computes", "How crowded the points are at every spot, drawn as rings like height lines."),
            ("Main arguments", "adjust makes the rings smoother or more detailed; h sets that by hand."),
            ("Using it", "Over a scatterplot, it shows where the points crowd together."),
        ],
    },
    StatPage {
        name: "stat_density_2d_filled()",
        tiles: [
            ("What it computes", "The same crowding as stat_density_2d(), drawn as filled bands."),
            ("Main arguments", "adjust and h set the smoothness; contour_var sets what the bands measure."),
            ("Using it", "Easier to read than rings; draw the points on top in a light colour."),
        ],
    },
    StatPage {
        name: "stat_manual()",
        tiles: [
            ("What it computes", "Whatever the function you give it returns, for each group."),
            ("Main arguments", "fun is your function, which takes the group's data; args its extra settings."),
            ("Using it", "For a calculation no other stat makes, such as the middle of each group."),
        ],
    },
    StatPage {
        name: "stat_qq_line()",
        tiles: [
            ("What it computes", "A straight line through where the points of a Q-Q plot would lie for normal data."),
            ("Main arguments", "It needs sample in aes(), the same as stat_qq(); line.p sets which points it goes through."),
            ("Using it", "Always add it together with stat_qq(), so you can see how far the points stray."),
        ],
    },
    StatPage {
        name: "stat_sf()",
        tiles: [
            ("What it computes", "Gets the shapes of a map ready for drawing, and how far they stretch."),
            ("Main arguments", "It needs a map from the sf package; geom = \"sf\" draws the shapes."),
            ("Using it", "geom_sf() uses it for you; calling it by name is rarely needed."),
        ],
    },
    StatPage {
        name: "stat_sf_coordinates()",
        tiles: [
            ("What it computes", "One point inside each shape on a map, as an x and a y."),
            ("Main arguments", "fun.geometry chooses how the point is found."),
            ("Using it", "geom_sf_text() and geom_sf_label() use it to place names on a map."),
        ],
    },
    StatPage {
        name: "stat_summary_2d()",
        tiles: [
            ("What it computes", "Cuts the plot into squares and works out a summary of z in each, such as the mean."),
            ("Main arguments", "It needs x, y and z; fun is the summary, bins how many squares across."),
            ("Using it", "Shows how a third value changes over a crowded scatterplot."),
        ],
    },
    StatPage {
        name: "stat_summary_bin()",
        tiles: [
            ("What it computes", "Cuts x into bins and works out a summary of y in each bin."),
            ("Main arguments", "fun gives the summary, bins or binwidth set the bins."),
            ("Using it", "Like stat_summary(), but for numbers on x with many different values."),
        ],
    },
    StatPage {
        name: "stat_summary_hex()",
        tiles: [
            ("What it computes", "The same as stat_summary_2d(), with hexagons instead of squares."),
            ("Main arguments", "It needs x, y and z; fun is the summary, bins how many hexagons across."),
            ("Using it", "It needs the hexbin package, installed once."),
        ],
    },
    StatPage {
        name: "stat_unique()",
        tiles: [
            ("What it computes", "Drops every row that is an exact copy of a row before it."),
            ("Main arguments", "None of its own: it looks at every column the layer uses."),
            ("Using it", "Use it as stat = \"unique\" so a spot is drawn once, not many times on top of itself."),
        ],
    },
];

pub(crate) fn stat_page(name: &str) -> Option<&'static StatPage> {
    STAT_PAGES.iter().find(|p| p.name == name)
}

/// A stat_ function's own page.
#[component]
pub fn GraphicsStat(topic: String, tile: String, fun: String) -> Element {
    let page = (topic == slug(PAGE) && tile == slug(TILE))
        .then(|| STAT_PAGES.iter().find(|p| fn_slug(p.name) == fun))
        .flatten();
    let back = rsx! {
        Link {
            class: "link link-primary text-sm",
            to: Route::GraphicsTile {
                topic: slug(PAGE),
                tile: slug(TILE),
            },
            "← {TILE}"
        }
    };
    let Some(p) = page else {
        return rsx! {
            div { class: "flex flex-col gap-3",
                {back}
                p { class: "text-sm", "No page called \"{topic}/{tile}/{fun}\"." }
            }
        };
    };
    let parent = subtopic_key(PAGE, TILE);
    let intro =
        crate::pages::graphics_topic::sub_tile_about(PAGE, TILE, p.name).unwrap_or_default();
    let key = stat_key(p.name);
    rsx! {
        div { class: "flex flex-col gap-6",
            div { class: "flex flex-col gap-1",
                {back}
                div { class: "flex items-center gap-2",
                    h1 { class: "font-mono text-2xl font-semibold", "{p.name}" }
                    if let Some(body) = info(&parent, p.name) {
                        InfoButton { title: p.name, body }
                    }
                }
                p { class: "text-sm text-base-content/70", "{intro}" }
            }
            div { class: "grid grid-cols-1 gap-4 sm:grid-cols-2 lg:grid-cols-3",
                for (n , a) in p.tiles.iter() {
                    div { key: "{n}", class: "card bg-base-100 shadow-sm",
                        div { class: "card-body gap-3",
                            div { class: "flex items-center gap-2",
                                h2 { class: "card-title", "{n}" }
                                if let Some(body) = info(&key, n) {
                                    InfoButton { title: "{n}", body }
                                }
                            }
                            p { class: "text-sm", "{a}" }
                        }
                    }
                }
            }
            StatList { current: p.name.to_string() }
        }
    }
}

/// The heading over the list; its info text is under (subtopic_key, ALL),
/// like each group heading's.
const ALL: &str = "stat_*() functions";

/// The list of every stat_ function, under one "stat_*() functions"
/// heading with its groups indented: on the Statistical Functions page
/// (`current: None`) and below each function's own tiles, where the
/// function shown is bold instead of a link.
#[component]
pub fn StatList(current: Option<String>) -> Element {
    let Some(s) = subtopic(PAGE, TILE) else {
        return rsx! {};
    };
    let key = subtopic_key(PAGE, TILE);
    rsx! {
        div { class: "flex items-center gap-2",
            h2 { class: "text-2xl font-semibold", "{ALL}" }
            if let Some(body) = info(&key, ALL) {
                InfoButton { title: ALL, body }
            }
        }
        div { class: "flex flex-col gap-1 border-l-2 border-base-300 pl-6 text-sm",
            for (i , (n , a)) in s.tiles.iter().enumerate() {
                div { key: "{n}", class: "contents",
                    if let Some((_, h)) = s.headings.iter().find(|(at, _)| *at == i) {
                        div { class: "mt-4 flex items-center gap-2",
                            h3 { class: "text-xl font-semibold", "{h}" }
                            if let Some(body) = info(&key, h) {
                                InfoButton { title: *h, body }
                            }
                        }
                    }
                    div { class: "flex flex-wrap items-center gap-x-2 gap-y-0 py-1",
                        if current.as_deref() == Some(*n) {
                            span { class: "font-mono text-sm font-bold", "{n}" }
                        } else if stat_page(n).is_some() {
                            Link {
                                class: "link link-primary font-mono text-sm",
                                to: Route::GraphicsStat {
                                    topic: slug(PAGE),
                                    tile: slug(TILE),
                                    fun: fn_slug(n),
                                },
                                "{n}"
                            }
                        } else {
                            span { class: "font-mono text-sm", "{n}" }
                        }
                        if let Some(body) = info(&key, n) {
                            InfoButton { title: "{n}", body }
                        }
                        span { class: "text-sm text-base-content/70", "{a}" }
                        PlotExampleLink { page: key.clone(), tile: *n }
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
    fn every_heading_has_info() {
        let s = subtopic(PAGE, TILE).unwrap();
        let key = subtopic_key(PAGE, TILE);
        for h in std::iter::once(ALL).chain(s.headings.iter().map(|(_, h)| *h)) {
            assert!(info(&key, h).is_some(), "no info text for heading {h}");
        }
        for (i, _) in s.headings {
            assert!(*i < s.tiles.len(), "heading at {i} matches no tile");
        }
    }

    #[test]
    fn slugs_drop_brackets_and_slashes() {
        assert_eq!(fn_slug("stat_bin()"), "stat-bin");
        assert_eq!(
            fn_slug("stat_bin2d() / stat_binhex()"),
            "stat-bin2d-stat-binhex"
        );
    }
}
