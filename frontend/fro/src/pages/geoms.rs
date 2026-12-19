//! The main geom_ functions of ggplot2, listed in the "geom_ layer" modal
//! (graphics_topic.rs, GEOM_TERM). Each function name is a link to its own
//! modal: what it draws, when to use it, and an example - the code and the
//! picture R draws.
//!
//! The code lives in `assets/geoms/<name>.R` and is included here, so it is
//! the very code that drew `<name>.png` beside it. After changing an .R
//! file, `just geom-images` redraws every picture with real R (and fails if
//! an example prints, warns or gives a message).
use crate::components::{InfoButton, InfoModal, INFO_PARA_CLASS};
use crate::pages::tile_info::info;
use dioxus::prelude::*;

#[derive(PartialEq)]
pub(crate) struct Geom {
    /// The function, with brackets: "geom_point()".
    name: &'static str,
    /// pde's short description, shown after the name in the list.
    short: &'static str,
    /// The modal text; paragraphs split on a blank line.
    info: &'static str,
    /// One sentence over the example.
    says: &'static str,
    code: &'static str,
    picture: Asset,
}

macro_rules! geom {
    ($name:literal, $short:literal, $file:literal, $says:literal, $info:literal) => {
        Geom {
            name: $name,
            short: $short,
            info: $info,
            says: $says,
            code: include_str!(concat!("../../assets/geoms/", $file, ".R")),
            picture: asset!(concat!("/assets/geoms/", $file, ".png")),
        }
    };
}

/// The groups of the list, each a heading and its functions. Two functions
/// pde listed on one line ("geom_segment() / geom_curve()") share a line
/// in the list; `pair` says which entries start such a line.
pub(crate) const GROUPS: &[(&str, &[Geom])] = &[
    (
        "Points",
        &[
            geom!("geom_point()", "scatter plot (points)", "point",
                "Each car in mtcars is one dot: its weight along the bottom, its miles per gallon up the side.",
                r#"geom_point() draws one dot for every row of the data. aes() says which column gives the place along the bottom (x) and which up the side (y).

It is the geom for a scatterplot: to see whether two measurements go together, such as weight and fuel use. You can also map a third column to colour, shape or size, so the dots show groups.

With many rows the dots pile on top of each other. Smaller dots, see-through dots (alpha), or geom_jitter() then help."#),
            geom!("geom_jitter()", "points with random noise (avoids overplotting)", "jitter",
                "Miles per gallon for each number of cylinders; the dots are shifted a little sideways so they do not hide each other.",
                r#"geom_jitter() is geom_point() that moves every dot a small random distance, so dots with the same values no longer land on top of each other.

That matters when one axis is a group, such as the number of cylinders: without jitter all the cars of a group stand in one column and many dots hide behind others.

width and height set how far the dots may move. Keep them small, so a dot still clearly belongs to its group. Because the moves are random, the picture changes a little each time; set.seed() keeps it the same."#),
        ],
    ),
    (
        "Lines",
        &[
            geom!("geom_line()", "line connecting points (ordered by x)", "line",
                "economics comes with ggplot2: the number of unemployed people in the USA, month by month.",
                r#"geom_line() joins the points with a line, going from left to right along the x-axis. ggplot2 sorts the rows by x first, so the order of the rows does not matter.

It is the geom for change over time: one point per day, month or year, joined into a line that shows the rise and fall.

To draw several lines, one per group, map the group column to colour (or to group). Without that, ggplot2 joins all the points into one zigzag line."#),
            geom!("geom_path()", "line connecting points in data order", "path",
                "Five points joined in the order of the rows, not from left to right; geom_point() marks each point.",
                r#"geom_path() joins the points in the order the rows come in the data, not sorted along x. So the line can go back, cross itself and loop.

Use it for a route or a movement: the track of a walk, the path of a storm, or how two measurements moved together over the years.

If you want a line from left to right, use geom_line() instead. With geom_path() the order of the rows decides the shape, so sort the data first when it matters."#),
            geom!("geom_step()", "step function line", "step",
                "A running total of sales: the line stays flat until the next day, then jumps.",
                r#"geom_step() joins the points with flat steps instead of slanted lines: the line stays at one value until the next point, then jumps straight up or down.

Use it for values that change all at once and then stay put: a running total, the number of people in a queue, a price that changes on certain days, or the share still waiting in a survival study.

A slanted line would suggest the value changed gradually between the points; steps show that it did not."#),
            geom!("geom_segment()", "line segments", "segment",
                "One straight line from the point (1, 1) to the point (4, 3).",
                r#"geom_segment() draws a straight line from one point to another. It needs four values: where it starts (x, y) and where it ends (xend, yend).

Use it to connect two values, such as before and after for each person, to draw lines from a point to the axis, or to point at something. With arrow it gets an arrowhead.

Each row of the data gives one segment, so a data frame of starts and ends draws many at once."#),
            geom!("geom_curve()", "curved segments", "curve",
                "The same two points, joined by a curve instead of a straight line.",
                r#"geom_curve() is geom_segment() with a bend: a curved line from (x, y) to (xend, yend).

It is mostly used for notes on a plot: a curved arrow from a label to the point it explains looks clear and does not cross other lines. It is also used for links between places on a map.

curvature sets how strong the bend is and which way it goes; a negative number bends the other way, and 0 gives a straight line."#),
        ],
    ),
    (
        "Reference lines",
        &[
            geom!("geom_hline()", "horizontal reference line", "hline",
                "A red line across the plot at the average miles per gallon.",
                r#"geom_hline() draws a horizontal line right across the plot, at the height you give with yintercept.

Use it to mark a reference: the average, a target, a limit, or zero. The points above and below it then stand out at once.

It does not use the data's aes(), so give yintercept a number directly. colour and linetype make it stand apart from the data."#),
            geom!("geom_vline()", "vertical reference line", "vline",
                "A dashed line straight up at a weight of 3 (3000 pounds).",
                r#"geom_vline() draws a vertical line from the bottom to the top of the plot, at the place you give with xintercept.

Use it to mark a moment or a limit along the x-axis: the day a law changed, a dose, a cut-off.

As with geom_hline(), give the position as a number, or as a date when x is a date. linetype = "dashed" keeps it from looking like data."#),
            geom!("geom_abline()", "line defined by slope/intercept", "abline",
                "A blue line that starts at 37 and drops 5 miles per gallon for every 1000 pounds.",
                r#"geom_abline() draws a straight line right across the plot, given by two numbers: intercept, where it crosses the side axis at x = 0, and slope, how much it goes up (or down, when negative) for each step along x.

Use it for a line you know in advance, such as the diagonal where x equals y (slope 1, intercept 0), to see which points lie above or below it.

For the line that best fits the data, let geom_smooth(method = "lm") work it out instead."#),
        ],
    ),
    (
        "Bars",
        &[
            geom!("geom_bar()", "bar chart (counts rows by default)", "bar",
                "How many cars in mtcars have 4, 6 or 8 cylinders: ggplot2 counts them itself.",
                r#"geom_bar() draws one bar per group, as tall as the number of rows in that group. You give it only x; ggplot2 does the counting.

Use it for questions such as how many people per town, or how many answers per choice. factor() around a number column, such as cylinders, makes ggplot2 treat it as groups.

If you already have the numbers, use geom_col() instead. Giving geom_bar() a y as well gives an error."#),
            geom!("geom_col()", "bar chart (uses a y value you supply)", "col",
                "Sales per day, already worked out: the bars are as tall as the amounts in the data.",
                r#"geom_col() draws a bar for each row, as tall as the y value in your data. Nothing is counted: the numbers are used as they are.

Use it when the data already holds the totals, averages or amounts: sales per day, the average score per class.

The bars come in alphabetical order of x. To use another order, make x a factor with the levels in the order you want, or reorder() it by the value."#),
            geom!("geom_histogram()", "histogram (bins a continuous variable)", "histogram",
                "faithful comes with R: minutes between eruptions of the Old Faithful geyser. There are two humps.",
                r#"geom_histogram() splits one numeric column into equal steps, called bins, and draws a bar for each step, as tall as the number of values in it.

It shows how the values are spread: where most of them are, whether one side runs out further, and whether there are two groups, as with the geyser here.

The number of bins changes the picture, so set bins or binwidth yourself; without them ggplot2 uses 30 and prints a message asking you to choose."#),
        ],
    ),
    (
        "Spread of the values",
        &[
            geom!("geom_boxplot()", "box-and-whisker plot", "boxplot",
                "Miles per gallon for 4, 6 and 8 cylinders: one box per group, side by side.",
                r#"geom_boxplot() sums up a numeric column in a box. The line is the median, the middle value; the box holds the middle half of the values; the whiskers reach to the values that are not too far out; dots beyond them are odd values.

Its strength is comparing groups: put a group on x and a measurement on y, and the boxes stand side by side.

A box hides how many values are behind it. Adding geom_jitter() on top shows every value too."#),
            geom!("geom_violin()", "violin plot", "violin",
                "Miles per gallon for each number of cylinders: each shape is wide where many cars are.",
                r#"geom_violin() draws, for each group, the density curve of its values mirrored on both sides, which gives a shape like a violin. It is wide where many values lie and thin where few do.

Like a box plot it compares groups side by side, but it also shows the shape: two humps, or values piled up at one end, which a box hides.

A small box plot inside the violin, added with geom_boxplot(width = 0.1), gives the median as well."#),
            geom!("geom_density()", "kernel density curve", "density",
                "The same geyser waiting times as the histogram, drawn as one smooth curve.",
                r#"geom_density() draws a smooth curve of how one numeric column is spread out: high where many values lie, low where few do. Think of it as a histogram smoothed into one line.

It shows the shape of the data without having to choose a number of bins, and several groups can be drawn over each other with colour or fill.

The height of the curve is not a count, and the area under it adds up to 1. adjust makes the curve smoother (more than 1) or follow more detail (less than 1)."#),
            geom!("geom_dotplot()", "dot plot", "dotplot",
                "Each dot is one car, stacked on its miles per gallon; binwidth = 1.5 sets how close values join one stack.",
                r#"geom_dotplot() stacks one dot for every value, in columns, like a histogram made of dots. You can count the dots, so no value is hidden.

It suits small data, up to about a hundred values. With more, the stacks become too tall.

Set binwidth, how close values must be to share a stack; otherwise ggplot2 picks one and prints a message. The y-axis shows meaningless numbers; theme(axis.text.y = element_blank()) can hide them."#),
        ],
    ),
    (
        "Trend lines and uncertainty",
        &[
            geom!("geom_smooth()", "fitted trend line (lm, loess, gam, etc.)", "smooth",
                "The cars again, with the straight line that fits them best and its grey band of uncertainty.",
                r#"geom_smooth() draws a trend line through the points: the general direction of the data, without every small bump. The grey band around it shows how sure that line is; a wide band means less sure.

method chooses how the line is made. "lm" draws a straight line; "loess" draws a smooth curve that follows bends, and is the default for small data. Writing the method and formula yourself also keeps ggplot2 from printing a message about the one it chose.

Draw it on top of geom_point(), so the reader sees both the data and the trend. se = FALSE leaves out the grey band."#),
            geom!("geom_errorbar()", "uncertainty bars", "errorbar",
                "Three groups, each with its average as a dot and a bar from the lowest to the highest likely value.",
                r#"geom_errorbar() draws a vertical bar with a short crossbar at each end, from ymin to ymax. It shows the uncertainty around a value: how far the true value might lie from the dot.

You work out the edges yourself first, for example the average minus and plus its margin of error, and put them in columns.

width sets the length of the crossbars; something like 0.2 keeps them neat. Draw the average with geom_point() or geom_col() as well."#),
            geom!("geom_linerange()", "uncertainty bars", "linerange",
                "The same three ranges as plain lines, without the crossbars or the dots.",
                r#"geom_linerange() draws a plain vertical line from ymin to ymax, without the crossbars of geom_errorbar().

It shows the same range more quietly, which reads better when there are many groups. geom_pointrange() is the same with a dot in the middle for the value itself.

As with geom_errorbar(), the edges must be in the data: work them out before plotting."#),
        ],
    ),
    (
        "Areas and bands",
        &[
            geom!("geom_ribbon()", "filled bands", "ribbon",
                "The usual low and high temperature for each month; the band between them is filled.",
                r#"geom_ribbon() fills the band between two lines: a lower edge ymin and an upper edge ymax at each x.

Use it for a range: low and high temperatures, the lowest and highest price of a day, or the uncertainty around a line, like the grey band of geom_smooth().

Draw it before a line in the middle, and use a light fill or alpha so the line stays visible."#),
            geom!("geom_area()", "area under a curve", "area",
                "The unemployment line again, with the area under it filled.",
                r#"geom_area() is a line with the area between it and zero filled in.

The filled area makes size stand out, and with a fill per group the areas stack on top of each other, showing how a total is made up over time.

Because the area starts at zero, it suits amounts that start at zero, such as counts or money, not values such as temperatures."#),
        ],
    ),
    (
        "Tiles and grids",
        &[
            geom!("geom_rect()", "rectangles", "rect",
                "A grey rectangle marks the 2008 financial crisis behind the unemployment line.",
                r#"geom_rect() draws rectangles given by their four edges: xmin, xmax, ymin and ymax.

It is mostly used to shade an area behind the data, such as a period of time or a range of normal values. -Inf and Inf as edges mean "all the way to the edge of the plot".

Add it before the other geoms, so it lies behind them. Layers are drawn in the order you add them."#),
            geom!("geom_tile()", "heatmap tiles", "tile",
                "A 5 by 5 grid; each tile's colour shows its value, from dark (small) to light (large).",
                r#"geom_tile() draws a tile, a filled rectangle, at each x and y, all the same size. Mapping a column to fill colours each tile by its value.

That makes a heatmap: a grid where colour shows the size of a number, such as sales per weekday and hour, or a table of correlations.

It works best when x and y are groups or evenly spaced numbers. For a large regular grid of numbers, geom_raster() does the same faster."#),
            geom!("geom_raster()", "fast image/raster", "raster",
                "faithfuld comes with ggplot2: a fine grid of how common each eruption length and waiting time is.",
                r#"geom_raster() is a fast geom_tile() for a regular grid: every tile the same size, with no gaps. It draws the grid as one image, which is much quicker when there are thousands of tiles.

Use it for big grids of numbers, such as heights on a map, a density surface, or the pixels of an image.

The grid has to be complete and evenly spaced. For uneven or loose tiles, use geom_tile()."#),
        ],
    ),
    (
        "Crowded points",
        &[
            geom!("geom_hex()", "hexagonal binning", "hex",
                "diamonds comes with ggplot2: about 54,000 diamonds. Each hexagon is coloured by how many diamonds fall in it.",
                r#"geom_hex() covers the plot with six-sided tiles and colours each one by how many points fall inside it. It is a histogram in two directions.

Use it instead of geom_point() when there are so many points, thousands or more, that the dots merge into one black area. The colours show where most of them really are.

bins sets how many hexagons go across. It needs the hexbin package installed."#),
            geom!("geom_density_2d()", "2D density contours", "density_2d",
                "Geyser eruptions: how long each lasted against the wait before it. The rings circle the two crowded areas.",
                r#"geom_density_2d() draws rings, like the height lines on a map, around the places where the points of a scatterplot are most crowded. The more rings, the higher the peak.

Use it on top of geom_point() when there are so many dots that you can no longer see where most of them are.

It needs two numeric columns, x and y. geom_density_2d_filled() fills the areas between the rings with colour instead."#),
        ],
    ),
    (
        "Text",
        &[
            geom!("geom_text()", "text labels", "text",
                "Eight cars, each drawn as its name instead of a dot.",
                r#"geom_text() writes text at each x and y, taken from the column you map to label. Each row gives one piece of text.

Use it to name the points of a scatterplot, or to write the number on top of each bar. With few points, names can replace the dots.

Labels that sit close together overlap, as the two Mazdas do here. nudge_x and nudge_y move them a little; the ggrepel package moves them apart automatically."#),
            geom!("geom_label()", "text in a rounded box", "label",
                "The same eight cars, each name in a white box.",
                r#"geom_label() is geom_text() with a white box behind each piece of text, with rounded corners.

The box keeps the text readable when it lies on top of lines, grid lines or coloured areas.

It takes more room than plain text, so it suits a few labels best, not dozens. fill changes the colour of the box."#),
        ],
    ),
    (
        "Maps",
        &[
            geom!("geom_sf()", "simple features (spatial data)", "sf",
                "The counties of North Carolina, from a map file that comes with the sf package, coloured by size.",
                r#"geom_sf() draws maps: countries, regions, roads or places, stored in a special kind of data frame that holds a shape for each row. These shapes are called simple features, hence sf.

You read such map data with the sf package, from files such as shapefiles or GeoJSON, and geom_sf() draws it with the right shapes and coordinates. Map a column to fill to colour each area by a number, which makes a map such as population per region.

The sf package has to be installed and loaded besides ggplot2."#),
        ],
    ),
];

/// Functions pde listed together on one line, shown on one line here too.
const PAIRS: &[(&str, &str)] = &[
    ("geom_segment()", "geom_curve()"),
    ("geom_rect()", "geom_tile()"),
    ("geom_hline()", "geom_vline()"),
    ("geom_ribbon()", "geom_area()"),
    ("geom_errorbar()", "geom_linerange()"),
];

/// pde's line for a pair: "line segments / curved segments".
const PAIR_SHORT: &[(&str, &str)] = &[
    ("geom_segment()", "line segments / curved segments"),
    ("geom_rect()", "rectangles / heatmap tiles"),
    ("geom_hline()", "horizontal / vertical reference lines"),
    ("geom_ribbon()", "filled bands / area under a curve"),
    ("geom_errorbar()", "uncertainty bars"),
];

/// The heading over the list, and the tile_info.rs page key for its info
/// text and each group heading's.
const ALL: &str = "The Main geom_ Functions";
const INFO_PAGE: &str = "geom_ layer";

/// The list in the geom_ layer modal: a heading per group, then a line per
/// function (or pair), each name a link to its own modal.
#[component]
pub fn GeomList() -> Element {
    rsx! {
        div { class: "mt-2 mb-2 flex items-center gap-2",
            h3 { class: "text-xl font-semibold", "{ALL}" }
            if let Some(body) = info(INFO_PAGE, ALL) {
                InfoButton { title: ALL, body }
            }
        }
        // The groups indented under the one heading, like the stat_ list.
        div { class: "gap-8 border-l-2 border-base-300 pl-6 lg:columns-2",
            for (heading , geoms) in GROUPS.iter() {
                div { key: "{heading}", class: "mb-4 break-inside-avoid",
                    div { class: "mb-1 flex items-center gap-2",
                        h4 { class: "font-semibold", "{heading}" }
                        if let Some(body) = info(INFO_PAGE, heading) {
                            InfoButton { title: *heading, body }
                        }
                    }
                    ul { class: "flex flex-col gap-1 text-sm",
                        for g in geoms.iter().filter(|g| !PAIRS.iter().any(|(_, b)| *b == g.name)) {
                            li { key: "{g.name}",
                                GeomLink { g }
                                if let Some((_, second)) = PAIRS.iter().find(|(a, _)| *a == g.name) {
                                    " / "
                                    GeomLink { g: find(second) }
                                    " — {pair_short(g.name)}"
                                } else {
                                    " — {g.short}"
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

fn find(name: &str) -> &'static Geom {
    GROUPS
        .iter()
        .flat_map(|(_, gs)| gs.iter())
        .find(|g| g.name == name)
        .expect("every paired geom is in GROUPS")
}

fn pair_short(first: &str) -> &'static str {
    PAIR_SHORT
        .iter()
        .find(|(a, _)| *a == first)
        .map_or("", |(_, s)| *s)
}

/// A function name that opens its modal: explanation on the left, the
/// example (sentence, code, picture) on the right.
#[component]
fn GeomLink(g: &'static Geom) -> Element {
    let mut open = use_signal(|| false);
    rsx! {
        button {
            class: "link link-primary font-mono",
            onclick: move |_| open.set(true),
            "{g.name}"
        }
        if open() {
            InfoModal {
                title: g.name,
                wide: true,
                onclose: move |_| open.set(false),
                div { class: "grid grid-cols-1 gap-8 md:grid-cols-2",
                    div {
                        for (i , para) in g.info.split("\n\n").enumerate() {
                            p { key: "{i}", class: INFO_PARA_CLASS, "{para}" }
                        }
                    }
                    div { class: "flex flex-col gap-2",
                        h4 { class: "text-lg font-semibold", "Example" }
                        p { class: "text-sm", "{g.says}" }
                        pre { class: "overflow-x-auto rounded bg-base-200 px-3 py-2 font-mono text-xs",
                            code { "{g.code.trim_end()}" }
                        }
                        // R draws on white; the frame keeps it a picture in dark mode too.
                        img {
                            class: "max-h-[55vh] w-auto max-w-full self-start rounded-box border border-base-300 bg-white",
                            src: g.picture,
                            alt: "The plot this code draws",
                        }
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
        for h in std::iter::once(ALL).chain(GROUPS.iter().map(|(h, _)| *h)) {
            assert!(info(INFO_PAGE, h).is_some(), "no info text for heading {h}");
        }
    }

    #[test]
    fn every_pair_is_listed() {
        for (a, b) in PAIRS {
            find(a);
            find(b);
            assert!(
                PAIR_SHORT.iter().any(|(x, _)| x == a),
                "{a} has no pair text"
            );
        }
    }
}
