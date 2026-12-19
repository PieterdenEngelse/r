//! The scatter plot's Functions page, /graphics/scatterplot/functions
//! (pde 2026-12-19): which ggplot2 functions make a scatter plot and which
//! can be added. Reached from the Functions tile on the Scatterplot page;
//! graphics_topic.rs hands the route to [`ScatterFunctions`].
//!
//! Every function name opens a modal: what it is, then a worked example
//! with its picture, from graphics_examples.rs under ("Scatterplot: Functions", name).
use crate::app::Route;
use crate::components::{InfoButton, InfoModal};
use crate::pages::datatype_topic::slug;
use crate::pages::graphics_examples::PlotExampleBody;
use crate::pages::tile_info::info;
use dioxus::prelude::*;
use dioxus_router::Link;

/// The chart and the tile this page belongs to.
const CHART: &str = "Scatterplot";
const TILE: &str = "Functions";
/// The key of this page's examples in graphics_examples.rs.
const PAGE: &str = "Scatterplot: Functions";

/// Whether (chart, tile) is this page - for the tile's link.
pub(crate) fn has_page(chart: &str, tile: &str) -> bool {
    chart == CHART && tile == TILE
}

/// Whether the URL segments are this page - for the route.
pub(crate) fn has_page_slug(topic: &str, tile: &str) -> bool {
    topic == slug(CHART) && tile == slug(TILE)
}

const SCATTER_INFO: &str = r#"A scatter plot shows two measurements of the same things at once: one along the bottom, one up the side. Every row of your data becomes one dot, placed where its two values meet. A car that weighs 3,000 lb and goes 20 miles per gallon becomes a dot above 3 and across from 20.

You use it to see whether two measurements go together. If the dots run downhill from left to right, one goes down as the other goes up, such as heavier cars going fewer miles. Uphill means both rise together. A shapeless cloud means they have little to do with each other.

It also shows what a table hides: groups that lie apart, a curve instead of a straight line, and odd dots far from the rest that may be mistakes.

Both measurements must be numbers. For a group against a number, a box plot or a strip chart fits better.

Going together is not the same as causing: two things can rise together because a third thing drives both."#;

/// (function, role, required)
const CORE: &[(&str, &str, &str)] = &[
    (
        "ggplot()",
        "Sets the data and global aesthetic mappings",
        "Yes",
    ),
    (
        "aes()",
        "Specifies which columns map to x-axis and y-axis",
        "Yes",
    ),
    (
        "geom_point()",
        "Draws points to form the scatter plot",
        "Yes",
    ),
];

/// (function, what it adds)
const OPTIONAL: &[(&str, &str)] = &[
    ("geom_smooth()", "Adds a trend line"),
    ("geom_jitter()", "Adds jitter to avoid overplotting"),
    (
        "geom_count() / geom_bin2d()",
        "Alternative when points overlap heavily",
    ),
    ("labs() / theme_*()", "Titles, axis labels, theme styling"),
];

/// (heading, [(function, purpose)])
type Section = (&'static str, &'static [(&'static str, &'static str)]);
const EXTRA: &[Section] = &[
    (
        "Adding Trend Lines and Smoothing",
        &[
            (
                "geom_smooth()",
                "Adds a fitted trend line (linear, loess, gam, etc.)",
            ),
            (
                "stat_smooth()",
                "The statistical transformation version of geom_smooth(), equivalent in usage",
            ),
            ("geom_quantile()", "Adds quantile regression lines"),
        ],
    ),
    (
        "Handling Overplotting (When Points Overlap Heavily)",
        &[
            (
                "geom_jitter()",
                "Adds random noise to points to reduce overlap",
            ),
            (
                "geom_count()",
                "Sizes points by the number of observations at that location",
            ),
            (
                "geom_bin2d() / geom_hex()",
                "Two-dimensional binning heatmaps, suitable for very dense data",
            ),
            (
                "position = \"jitter\"",
                "Parameter inside geom_point(), equivalent to using geom_jitter()",
            ),
        ],
    ),
    (
        "Adding Annotations",
        &[
            (
                "annotate()",
                "Adds text, rectangles, line segments, etc. at specified coordinates",
            ),
            (
                "geom_text() / geom_label()",
                "Adds text labels (mapped from data columns)",
            ),
            (
                "geom_hline() / geom_vline() / geom_abline()",
                "Reference lines (horizontal, vertical, diagonal)",
            ),
            (
                "geom_rug()",
                "Marginal rug plot, showing distribution of individual variables",
            ),
            ("geom_segment() / geom_curve()", "Line segments or curves"),
        ],
    ),
    (
        "Adjusting Scales and Coordinates",
        &[
            ("scale_x_log10() / scale_y_log10()", "Log-scale axes"),
            (
                "scale_x_continuous() / scale_y_continuous()",
                "Customize axis breaks, labels, limits, transforms",
            ),
            (
                "scale_colour_gradient() / scale_colour_manual()",
                "Customize color mappings",
            ),
            ("coord_flip()", "Swaps x and y axes"),
            ("coord_fixed()", "Fixes aspect ratio (e.g., 1:1)"),
            (
                "coord_cartesian()",
                "Zooms in on a region without dropping data",
            ),
        ],
    ),
    (
        "Styling and Themes",
        &[
            (
                "theme()",
                "Fine-grained control over titles, backgrounds, grid lines, legends, etc.",
            ),
            (
                "theme_minimal() / theme_bw() / theme_classic()",
                "Complete theme presets",
            ),
            (
                "element_text() / element_line() / element_rect() / element_blank()",
                "Theme element functions, used inside theme()",
            ),
            (
                "labs() / ggtitle() / xlab() / ylab()",
                "Titles and axis labels",
            ),
        ],
    ),
    (
        "Faceting (Splitting into Subplots)",
        &[
            (
                "facet_wrap()",
                "Splits into multiple panels by one variable",
            ),
            ("facet_grid()", "Splits into a grid by two variables"),
        ],
    ),
];

/// What a function is and how to use it, for its modal.
fn explain(name: &str) -> Option<&'static str> {
    Some(match name {
        "ggplot()" => {
            r#"ggplot() starts every ggplot2 plot. You give it the data, a data frame, and usually the mapping with aes(): ggplot(mtcars, aes(x = wt, y = mpg)).

On its own it draws only an empty frame with axes. The dots, lines or bars come from the layers you add after it with plus signs.

What you give to ggplot() is shared by every layer after it. That is why it is called global: write the data and aes() once in ggplot(), and geom_point(), geom_smooth() and the rest all use them.

The data must be a data frame, with one row per observation. Columns in aes() are written bare, without quotes and without mtcars$.

A common mistake is putting the plus sign at the start of the next line instead of the end of this one: R then draws the empty frame and complains about the rest."#
        }
        "aes()" => {
            r#"aes() is short for aesthetics: the visible properties of a dot, such as its place, colour, size and shape. Inside aes() you link each property to a column: aes(x = wt, y = mpg) puts weight along the bottom and miles per gallon up the side.

For a scatter plot you need at least x and y. Add colour = to colour the dots by a column, size = to size them, shape = to give groups their own shapes. ggplot2 then makes the legend for you.

A column of numbers gives a range of colours from dark to light; a column of groups gives one clear colour per group. Use factor() to make numbers such as 4, 6 and 8 into groups.

The usual mistake: a fixed colour goes outside aes(), as in geom_point(colour = "blue"). Inside aes(), "blue" is treated as data, and you get a red dot with a legend saying blue."#
        }
        "geom_point()" => {
            r#"geom_point() is the layer that draws a scatter plot: one dot for every row, at the place aes() gives it.

Settings for all dots go inside the brackets: colour = for the colour, size = for the size, shape = for the shape (a number, such as 17 for a triangle), and alpha = for see-through, from 0 (invisible) to 1 (solid). alpha = 0.3 helps when dots lie on top of each other.

Settings that should follow your data go in aes() instead, such as aes(colour = Species).

Missing values cannot be drawn: geom_point() leaves those rows out and says how many in a warning.

When many dots share the same place, you see fewer dots than there are rows. geom_jitter() and geom_count() help."#
        }
        "geom_smooth()" => {
            r#"geom_smooth() draws a trend line through the dots: the general direction, past the scatter of single points.

method = says what kind of line: "lm" for a straight line, "loess" for a curve that bends with the data, and "gam" for a curve for large data sets. Without method, ggplot2 picks one and prints a message saying which. Add formula = y ~ x to keep it quiet.

The grey band shows how sure the line is: narrow where there are many points, wide where few. se = FALSE leaves it out.

Draw it after geom_point(), so the line lies on top of the dots.

A line that fits well shows that two things go together, not that one causes the other. And never trust the line beyond the ends of your data."#
        }
        "geom_jitter()" => {
            r#"When many rows have the same values, their dots lie exactly on top of each other: you see one dot where there are twenty. This is called overplotting.

geom_jitter() moves each dot a small random distance, so piled-up dots spread out and you can see how many there are. width = and height = say how far it may move them sideways and up and down; height = 0 keeps the true values up the side.

It suits data with few different values, such as whole numbers or groups.

The moves are random, so the picture changes a little each time. Put set.seed() with any number before it to get the same picture every time.

Do not jitter so far that dots move into another group, and remember the exact places are no longer true."#
        }
        "geom_count() / geom_bin2d()" => {
            r#"Both are for scatter plots where too many dots lie on top of each other to see.

geom_count() keeps the dots in their places and sizes them by how many rows share each place: good for whole numbers, as in the example.

geom_bin2d() cuts the whole plot into squares and colours each square by how many dots fall in it: good for thousands of rows, where even sized dots would form one blob.

Both add a legend that says what the size or colour means."#
        }
        "labs() / theme_*()" => {
            r#"Two quick ways to make a plot ready to show others.

labs() sets the texts: the title, the axis names and the legend titles, instead of bare column names.

A theme_*() function, such as theme_minimal(), theme_bw() or theme_classic(), changes the whole look at once: background, grid, frame.

Add both at the end of the plot with plus signs. Each has its own link on this page with more detail."#
        }
        "stat_smooth()" => {
            r#"stat_smooth() does exactly what geom_smooth() does, written from the other side. Every ggplot2 layer has a stat, which works something out, and a geom, which draws it. geom_smooth() and stat_smooth() are the same pair, and take the same settings: method, formula, se.

Most people write geom_smooth(), which reads more naturally. stat_smooth() is useful when you want the result drawn by another geom, such as stat_smooth(geom = "point") to draw the fitted values as dots.

Everything said about geom_smooth() holds here: give method and formula to avoid the message, and read the grey band as how sure the line is."#
        }
        "geom_quantile()" => {
            r#"geom_quantile() draws lines that split the dots into shares. By default three: one with a quarter of the dots below it, one with half, and one with three quarters. This is called quantile regression.

A trend line from geom_smooth() follows the average. Quantile lines also show the spread: if they fan out, the dots scatter more at one end.

quantiles = chooses the lines, such as c(0.1, 0.5, 0.9) for the lowest tenth, the middle and the highest tenth. Add formula = y ~ x to avoid a message.

It needs the package quantreg: install it once with install.packages("quantreg")."#
        }
        "geom_count()" => {
            r#"geom_count() handles dots that lie on top of each other differently from jitter: it keeps every dot in its true place, and makes it bigger the more rows share that place.

The legend, called n, shows how many rows a dot of each size stands for.

It works best when the values are whole numbers or rounded, so that many rows really share a spot. With values that are all slightly different, every dot gets the smallest size and nothing changes.

It is the geom that goes with stat_sum()."#
        }
        "geom_bin2d() / geom_hex()" => {
            r#"With thousands of rows, a scatter plot turns into one solid blob. geom_bin2d() cuts the plot into a grid of squares and colours each square by how many dots fall in it, like a heat map. Light colours mean many, dark mean few.

geom_hex() does the same with hexagons, which often look smoother. It needs the package hexbin: install it once with install.packages("hexbin").

bins = sets how many squares across: more bins, more detail.

You lose the single dots, so odd values are easy to miss. Look at a normal scatter plot of a sample too."#
        }
        "position = \"jitter\"" => {
            r#"Every geom has a position setting that says how to move things before drawing. position = "jitter" inside geom_point() moves each dot a little at random, which is exactly what geom_jitter() does.

geom_jitter() is the shorter way to write it. The long way is handy when you want to say how far: position = position_jitter(width = 0.2, height = 0, seed = 1) moves dots only sideways, and seed = gives the same picture every time.

Without settings, dots move both sideways and up and down, so the values up the side are no longer exact."#
        }
        "annotate()" => {
            r#"annotate() adds one thing at a place you choose yourself, not from your data: a text, a box, a line or an arrow.

The first word says what: "text", "rect" for a box, "segment" for a line, "point" for a dot. Then the place, in the units of your axes: x and y for a text; xmin, xmax, ymin and ymax for a box. Add label = for the words, and colour, fill or alpha for the look.

Use it to point out something: a group, an odd value, a limit.

A common mistake is geom_text() for one note: it writes the note once for every row of the data, all on top of each other. annotate() writes it once."#
        }
        "geom_text() / geom_label()" => {
            r#"geom_text() writes a text at each dot, taken from a column: aes(label = name). geom_label() does the same with a small white box around each text, which is easier to read on top of other things.

nudge_x = and nudge_y = move the texts a little away from their dots. size = sets the text size, and check_overlap = TRUE in geom_text() leaves out texts that would cover others.

Labels quickly overlap when there are many dots. Label only a few rows, or use the extra package ggrepel, whose geom_text_repel() pushes the labels apart.

The label column must exist in the data: here the car names are first copied from the row names into a column."#
        }
        "geom_hline() / geom_vline() / geom_abline()" => {
            r#"These draw straight reference lines across the whole plot: a fixed level to compare the dots with.

geom_hline(yintercept = 20) draws a horizontal line at 20 on the side axis. geom_vline(xintercept = 3) draws a vertical line at 3 on the bottom axis. geom_abline(intercept = , slope = ) draws a sloping line: it starts at intercept where x is 0, and rises by slope for each step along x (falls, if slope is negative).

colour =, linetype = ("dashed", "dotted") and linewidth = set the look.

Use them for a target, an average, a limit, or the line y = x to compare two measurements of the same thing."#
        }
        "geom_rug()" => {
            r#"geom_rug() draws a small tick along the edges of the plot for every row: along the bottom for its x value, up the side for its y value. Together the ticks look like the fringe of a rug.

They show how each measurement on its own is spread, next to the scatter plot that shows both together. Where ticks crowd, many rows have values there.

sides = chooses the edges: "b" for bottom, "l" for left, "bl" for both (the default), "trbl" for all four.

With many rows the ticks merge into a dark band; add alpha = 0.3 to make them see-through."#
        }
        "geom_segment() / geom_curve()" => {
            r#"geom_segment() draws a straight line from a start point to an end point; geom_curve() draws a bent one between the same points.

Each needs four values in aes(): x and y for the start, xend and yend for the end. Put them in a small data frame of their own and give it with data =, as in the example, so the line is drawn once and not once per row of the main data.

curvature = says how much geom_curve() bends: 0 is straight, negative bends the other way. arrow = arrow() adds an arrow head to either one.

For a single line, annotate("segment", ...) is shorter."#
        }
        "scale_x_log10() / scale_y_log10()" => {
            r#"A log scale spaces the axis by multiplication instead of addition: the steps 1, 10, 100, 1000 are equally far apart.

Use it when values range from very small to very large, such as prices, incomes or animal weights. On a normal axis the small values all crowd into a corner; on a log scale they spread out, and a bent cloud often becomes a straight line.

scale_x_log10() changes the bottom axis, scale_y_log10() the side. The numbers on the axis stay the real values; only the spacing changes.

Values of 0 or below cannot be shown on a log scale: ggplot2 drops them with a warning."#
        }
        "scale_x_continuous() / scale_y_continuous()" => {
            r#"These control a number axis in detail. The main settings:

name = for the axis title. breaks = for where the numbers stand, such as breaks = 1:6 or seq(0, 40, by = 10). labels = for what is written there, such as labels = scales::comma for 1,000 instead of 1000. limits = c(low, high) for where the axis starts and ends.

Watch out: rows outside limits are dropped before anything is worked out, with a warning, and a trend line changes. To zoom in without dropping rows, use coord_cartesian().

The _x_ version is for the bottom axis, the _y_ version for the side."#
        }
        "scale_colour_gradient() / scale_colour_manual()" => {
            r#"When aes() colours the dots by a column, a colour scale decides which colours are used.

For a column of numbers, scale_colour_gradient(low = "yellow", high = "red") runs the colours from one to the other.

For groups, scale_colour_manual(values = c(...)) gives each group the colour you pick. Name the colours after the groups, as in c("4" = "darkgreen"), so they cannot get mixed up.

name = sets the legend title.

Choose colours that colour-blind readers can tell apart: avoid red against green as the only difference. scale_colour_viridis_d() is a safe ready-made choice."#
        }
        "coord_flip()" => {
            r#"coord_flip() swaps the two axes: what ran along the bottom now runs up the side, and the other way round.

In a scatter plot this is rarely needed: you can simply swap x and y in aes(). It is more useful for bar charts and box plots with long group names, which fit better when the bars lie on their side.

Settings for the axes still follow the original names: after the flip, scale_x_ settings apply to the axis that is now up the side."#
        }
        "coord_fixed()" => {
            r#"coord_fixed() makes one unit as long on the bottom axis as on the side axis, so the picture is not stretched either way.

Use it when both axes measure the same thing in the same units, such as two lengths in centimetres, or a measurement before and after. Then a line going up at 45 degrees really means equal values.

ratio = changes the proportion: ratio = 2 makes one unit up the side twice as long as one along the bottom.

Without it, ggplot2 stretches the plot to fill the space, which can make a steep slope look flat."#
        }
        "coord_cartesian()" => {
            r#"coord_cartesian(xlim = c(2, 4)) zooms in on part of the plot, like a magnifying glass. All rows stay in the data; you only look at a smaller region.

That is the difference from limits = in scale_x_continuous() or xlim(): those drop the rows outside before anything is worked out, so a trend line or a box plot changes. With coord_cartesian(), the trend line is still worked out from all rows.

ylim = zooms the side axis the same way."#
        }
        "theme()" => {
            r#"theme() changes single parts of the look that have nothing to do with your data: the title's size, the background, the grid lines, the legend's place.

Each part has a name, such as plot.title, panel.background, panel.grid.major, axis.text or legend.position. You give each a new look with an element function: element_text() for texts, element_line() for lines, element_rect() for backgrounds and frames, element_blank() to remove it.

legend.position = "bottom" moves the legend; "none" removes it.

Put theme() after a complete theme such as theme_minimal(): a complete theme resets everything, so a theme() before it would be undone."#
        }
        "theme_minimal() / theme_bw() / theme_classic()" => {
            r#"A complete theme changes the whole look of the plot in one go. The data stays the same.

theme_minimal(): white background, light grid, no frame. theme_bw(): white background with a thin frame and grid, good for print. theme_classic(): no grid, just plain axis lines, like a chart in a book. The default is theme_grey(), with its grey background.

base_size = changes all text sizes at once, such as theme_minimal(base_size = 16) for slides.

theme_set(theme_minimal()) at the top of a script uses it for every plot after it."#
        }
        "element_text() / element_line() / element_rect() / element_blank()" => {
            r#"These four functions describe how a part of the plot looks. You use them only inside theme().

element_text() for texts: size, colour, face ("bold", "italic"), angle, such as angle = 45 for slanted axis numbers. element_line() for lines: colour, linewidth, linetype. element_rect() for boxes and backgrounds: fill for the inside, colour for the border. element_blank() removes the part completely.

Each matches the kind of part: a text part such as axis.title takes element_text(), a line part such as panel.grid takes element_line(). Giving the wrong one gives an error."#
        }
        "labs() / ggtitle() / xlab() / ylab()" => {
            r#"These set the texts of a plot. Without them, the axes show the bare column names, such as wt and mpg, which readers may not understand.

labs() sets several at once: title =, subtitle =, caption = for a note at the bottom, x =, y =, and the legend titles by their aesthetic, such as colour = "Cylinders".

ggtitle("..."), xlab("...") and ylab("...") each set one text, and do the same as the matching parts of labs().

Give units in the axis names, such as "Weight (1000 lb)". \n inside a text starts a new line."#
        }
        "facet_wrap()" => {
            r#"facet_wrap() splits a plot into small panels, one per group, all with the same axes. ~ cyl means: by cyl.

Comparing groups side by side is often clearer than colouring them in one crowded plot.

ncol = or nrow = sets how the panels are laid out. scales = "free" lets each panel have its own axes, but then the panels are harder to compare.

Each panel's title is the group's value. For clearer titles, give the column clearer values first, such as names instead of numbers."#
        }
        "facet_grid()" => {
            r#"facet_grid() splits a plot by two columns at once: one column decides the rows of panels, the other the columns. drv ~ cyl means rows by drv, columns by cyl.

Every combination gets a panel, even ones no row has: those stay empty, which itself tells you something.

Use . for no split in one direction: . ~ cyl gives one row of panels, like facet_wrap() but always in one line.

With many groups the panels become tiny; then facet_wrap() by one column is often better."#
        }
        _ => return None,
    })
}

/// A function's name as a link that opens its modal: the explanation in
/// two columns, then the example across the full width.
#[component]
fn FunctionLink(name: &'static str) -> Element {
    let mut open = use_signal(|| false);
    let body = explain(name).unwrap_or_default();
    rsx! {
        button {
            class: "link link-primary text-left font-mono text-xs",
            aria_label: "What {name} does, with an example",
            onclick: move |_| open.set(true),
            "{name}"
        }
        if open() {
            InfoModal {
                title: "{name}",
                body: body.to_string(),
                long: true,
                onclose: move |_| open.set(false),
                h4 { class: "mt-4 mb-2 text-lg font-semibold [column-span:all]", "Example" }
                PlotExampleBody { page: PAGE.to_string(), tile: name }
            }
        }
    }
}

/// One function's line in the list.
const LINE: &str = "flex flex-wrap items-center gap-x-2 gap-y-0 py-1";
/// The heading over the list, and the first two group headings; their info
/// texts are in tile_info.rs under (PAGE, heading), like the other groups'.
const ALL: &str = "Scatter plot functions";
const CORE_HEADING: &str = "Core Functions";
const OPTIONAL_HEADING: &str = "Optional Additional Functions";

#[component]
pub fn ScatterFunctions() -> Element {
    rsx! {
        div { class: "flex flex-col gap-6",
            div { class: "flex flex-col gap-1",
                Link {
                    class: "link link-primary text-sm",
                    to: Route::GraphicsTopic {
                        topic: slug(CHART),
                    },
                    "← {CHART}"
                }
                div { class: "flex items-center gap-2",
                    h1 { class: "text-2xl font-semibold", "{TILE}" }
                    if let Some(body) = info(CHART, TILE) {
                        InfoButton { title: TILE, body }
                    }
                }
                // "scatter" opens what a scatter plot is.
                p { class: "text-sm",
                    "A "
                    InfoButton { title: "Scatter plot", body: SCATTER_INFO, label: "scatter" }
                    " plot itself does not have a fixed \"number of functions\"; it is a combination of layers in ggplot2. The core is 1 geom function (geom_point()), but to complete a scatter plot you also need the basic ggplot() and aes() functions."
                }
            }
            // One heading over every group, the groups indented under it as
            // compact lines, an info button on each heading (pde, 2026-12-19).
            div { class: "flex items-center gap-2",
                h2 { class: "text-2xl font-semibold", "{ALL}" }
                if let Some(body) = info(PAGE, ALL) {
                    InfoButton { title: ALL, body }
                }
            }
            div { class: "flex flex-col gap-1 border-l-2 border-base-300 pl-6 text-sm",
                GroupHeading { heading: CORE_HEADING }
                for (name , role , req) in CORE.iter() {
                    div { key: "{name}", class: LINE,
                        FunctionLink { name: *name }
                        span { class: "text-sm text-base-content/70", "{role}" }
                        span { class: "text-sm text-base-content/70", "· Required: {req}" }
                    }
                }
                p { class: "py-1 text-sm", "The official documentation clearly states: geom_point() is the geom used to create scatter plots." }
                GroupHeading { heading: OPTIONAL_HEADING }
                p { class: "py-1 text-sm", "A scatter plot can be stacked with multiple layers, common additions include:" }
                for (name , what) in OPTIONAL.iter() {
                    div { key: "optional {name}", class: LINE,
                        FunctionLink { name: *name }
                        span { class: "text-sm text-base-content/70", "{what}" }
                    }
                }
                for (heading , rows) in EXTRA.iter() {
                    div { key: "{heading}", class: "contents",
                        GroupHeading { heading: *heading }
                        for (name , purpose) in rows.iter() {
                            div { key: "{name}", class: LINE,
                                FunctionLink { name: *name }
                                span { class: "text-sm text-base-content/70", "{purpose}" }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// A group heading in the list, with its info button.
#[component]
fn GroupHeading(heading: &'static str) -> Element {
    rsx! {
        div { class: "mt-4 flex items-center gap-2",
            h3 { class: "text-xl font-semibold", "{heading}" }
            if let Some(body) = info(PAGE, heading) {
                InfoButton { title: heading, body }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pages::graphics_examples::example;

    /// Every function on the page has an explanation and an example.
    #[test]
    fn every_heading_has_info() {
        let headings = [ALL, CORE_HEADING, OPTIONAL_HEADING]
            .into_iter()
            .chain(EXTRA.iter().map(|(h, _)| *h));
        for h in headings {
            assert!(info(PAGE, h).is_some(), "no info text for heading {h}");
        }
    }

    #[test]
    fn every_function_explained() {
        let names = CORE
            .iter()
            .map(|(n, _, _)| *n)
            .chain(OPTIONAL.iter().map(|(n, _)| *n))
            .chain(
                EXTRA
                    .iter()
                    .flat_map(|(_, rows)| rows.iter().map(|(n, _)| *n)),
            );
        for n in names {
            assert!(explain(n).is_some(), "no explanation for {n}");
            assert!(example(PAGE, n).is_some(), "no example for {n}");
        }
    }
}
