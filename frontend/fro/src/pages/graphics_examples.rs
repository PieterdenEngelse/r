//! One worked example for every tile on Graphics, on each chart's own
//! page, and on a chart tile's own page (graphics_topic.rs): a sentence, the code, and the picture R draws.
//!
//! The code lives in `assets/graphics/<page>--<tile>.R` and is included
//! here, so it is the very code that drew the picture beside it,
//! `<page>--<tile>.png`. After changing an .R file, `just graphics-images`
//! redraws every picture with real R (and fails if an example prints,
//! warns or gives a message: the modal shows no output).
use crate::components::InfoModal;
use dioxus::prelude::*;

pub(crate) struct PlotExample {
    /// "Graphics" for a tile on Graphics, the chart's name for a tile on
    /// its page, and "<chart>: <tile>" (subtopic_key) one page further down.
    page: &'static str,
    tile: &'static str,
    says: &'static str,
    code: &'static str,
    picture: Asset,
}

macro_rules! ex {
    ($page:literal, $tile:literal, $says:literal, $code:literal, $png:literal) => {
        PlotExample {
            page: $page,
            tile: $tile,
            says: $says,
            code: include_str!(concat!("../../assets/graphics/", $code)),
            picture: asset!($png),
        }
    };
}

const EXAMPLES: &[PlotExample] = &[
    ex!("Graphics", "Plot", "Given one set of numbers, plot() draws a dot for each, in order: the place along the bottom, the value up the side.",
        "graphics--plot.R", "/assets/graphics/graphics--plot.png"),
    ex!("Graphics", "Line", "Six monthly temperatures; type = \"l\" joins them with a line, so the rise is plain to see.",
        "graphics--line.R", "/assets/graphics/graphics--line.png"),
    ex!("Graphics", "Scatterplot", "mtcars is a data set that comes with R: 32 cars. Each dot is one car, its weight along the bottom and its miles per gallon up the side.",
        "graphics--scatterplot.R", "/assets/graphics/graphics--scatterplot.png"),
    ex!("Graphics", "Pie charts", "Four amounts become four slices, each as big as its share of the total.",
        "graphics--pie-charts.R", "/assets/graphics/graphics--pie-charts.png"),
    ex!("Graphics", "Bars", "A named set of numbers: one bar per day, the names written underneath.",
        "graphics--bars.R", "/assets/graphics/graphics--bars.png"),
    ex!("Graphics", "Histogram", "How the miles per gallon of the 32 cars in mtcars are spread: each bar counts the cars in one step.",
        "graphics--histogram.R", "/assets/graphics/graphics--histogram.png"),
    ex!("Graphics", "Box plot", "airquality comes with R: daily readings in New York. The box shows where the middle of the temperatures lies.",
        "graphics--box-plot.R", "/assets/graphics/graphics--box-plot.png"),
    ex!("Graphics", "Strip chart", "Every car's miles per gallon as its own dot along one line; pch = 19 makes the dots solid.",
        "graphics--strip-chart.R", "/assets/graphics/graphics--strip-chart.png"),
    ex!("Graphics", "ggplot2", "The same cars, drawn with ggplot2: aes() puts weight and miles on the axes and colours each dot by its number of cylinders.",
        "graphics--ggplot2.R", "/assets/graphics/graphics--ggplot2.png"),
    ex!("Plot", "Titles and labels", "main writes the title over the plot; xlab and ylab replace the column names on the axes with plain words.",
        "plot--titles-and-labels.R", "/assets/graphics/plot--titles-and-labels.png"),
    ex!("Plot", "Colours and shapes", "col = \"blue\" colours the dots, pch = 19 makes them solid circles, and cex = 1.5 draws them half as big again.",
        "plot--colours-and-shapes.R", "/assets/graphics/plot--colours-and-shapes.png"),
    ex!("Plot", "Adding to a plot", "abline() draws a red line across at the average, and legend() says what the line means.",
        "plot--adding-to-a-plot.R", "/assets/graphics/plot--adding-to-a-plot.png"),
    ex!("Line", "Drawing one", "Six months of sales; type = \"l\" draws a line through them instead of dots.",
        "line--drawing-one.R", "/assets/graphics/line--drawing-one.png"),
    ex!("Line", "More than one line", "plot() draws the first shop, lines() adds the second, and legend() names them. ylim makes room for both.",
        "line--more-than-one-line.R", "/assets/graphics/line--more-than-one-line.png"),
    ex!("Line", "Line styles", "lty = 2 makes the line dashed and lwd = 3 makes it three times as thick.",
        "line--line-styles.R", "/assets/graphics/line--line-styles.png"),
    ex!("Scatterplot", "Drawing one", "Horsepower along the bottom, miles per gallon up the side: stronger cars go fewer miles.",
        "scatterplot--drawing-one.R", "/assets/graphics/scatterplot--drawing-one.png"),
    ex!("Scatterplot", "Showing groups", "iris comes with R: 150 flowers of three kinds. col = iris$Species gives each kind its own colour, and they lie clearly apart.",
        "scatterplot--showing-groups.R", "/assets/graphics/scatterplot--showing-groups.png"),
    ex!("Scatterplot", "A trend line", "lm() works out the straight line that fits the dots best, and abline() draws it in red.",
        "scatterplot--a-trend-line.R", "/assets/graphics/scatterplot--a-trend-line.png"),
    ex!("Pie charts", "Drawing one", "Three counts and a label for each slice.",
        "pie-charts--drawing-one.R", "/assets/graphics/pie-charts--drawing-one.png"),
    ex!("Pie charts", "Percentages", "Work out each share as a percentage, then paste0() glues name and percentage together for the labels.",
        "pie-charts--percentages.R", "/assets/graphics/pie-charts--percentages.png"),
    ex!("Pie charts", "Bars instead", "The same four amounts as bars: which is bigger, and by how much, is easier to see.",
        "pie-charts--bars-instead.R", "/assets/graphics/pie-charts--bars-instead.png"),
    ex!("Bars", "Counting groups", "table() counts the cars with 4, 6 and 8 cylinders, and barplot() draws one bar per count.",
        "bars--counting-groups.R", "/assets/graphics/bars--counting-groups.png"),
    ex!("Bars", "Two groupings", "table() of two columns counts cars by gearbox and cylinders; beside = TRUE puts the two gearboxes next to each other.",
        "bars--two-groupings.R", "/assets/graphics/bars--two-groupings.png"),
    ex!("Bars", "Lying down", "horiz = TRUE lays the bars down and las = 1 turns the names upright; par(mar = ...) widens the left margin so they fit.",
        "bars--lying-down.R", "/assets/graphics/bars--lying-down.png"),
    ex!("Histogram", "Drawing one", "The daily temperatures in airquality: most days were between 70 and 90.",
        "histogram--drawing-one.R", "/assets/graphics/histogram--drawing-one.png"),
    ex!("Histogram", "Number of bars", "The same temperatures, with breaks = 20 asking for about 20 bars: more detail, more ups and downs.",
        "histogram--number-of-bars.R", "/assets/graphics/histogram--number-of-bars.png"),
    ex!("Histogram", "Reading the shape", "Ozone is low on most days, with a long tail of a few very high days to the right.",
        "histogram--reading-the-shape.R", "/assets/graphics/histogram--reading-the-shape.png"),
    ex!("Box plot", "Reading the box", "The thick line is the middle value, about 19 miles per gallon; half of all cars lie inside the box.",
        "box-plot--reading-the-box.R", "/assets/graphics/box-plot--reading-the-box.png"),
    ex!("Box plot", "Comparing groups", "mpg ~ cyl means miles per gallon split by cylinders: one box per group, side by side.",
        "box-plot--comparing-groups.R", "/assets/graphics/box-plot--comparing-groups.png"),
    ex!("Box plot", "Odd values", "The dots above the top whisker are a few days with far more ozone than the rest.",
        "box-plot--odd-values.R", "/assets/graphics/box-plot--odd-values.png"),
    ex!("Strip chart", "Drawing one", "A dot for each day's temperature; many fall on the same spot and hide each other.",
        "strip-chart--drawing-one.R", "/assets/graphics/strip-chart--drawing-one.png"),
    ex!("Strip chart", "Overlapping dots", "Cars have 3, 4 or 5 gears; method = \"stack\" piles equal values up, so you can count them.",
        "strip-chart--overlapping-dots.R", "/assets/graphics/strip-chart--overlapping-dots.png"),
    ex!("Strip chart", "On a box plot", "A box plot first, then stripchart() with add = TRUE draws every car on top of it.",
        "strip-chart--on-a-box-plot.R", "/assets/graphics/strip-chart--on-a-box-plot.png"),
    ex!("ggplot2", "Getting started", "Install once, load in every session, then draw: here a histogram of miles per gallon.",
        "ggplot2--getting-started.R", "/assets/graphics/ggplot2--getting-started.png"),
    ex!("ggplot2", "The three parts", "The data (mtcars), aes() saying which column goes where, and geom_point() to draw dots.",
        "ggplot2--the-three-parts.R", "/assets/graphics/ggplot2--the-three-parts.png"),
    ex!("ggplot2", "Adding layers", "Each + adds a layer: blue dots, a title and axis names, then facet_wrap() for one small panel per number of cylinders.",
        "ggplot2--adding-layers.R", "/assets/graphics/ggplot2--adding-layers.png"),
    ex!(
        "ggplot2: Getting started",
        "Installing",
        "install.packages() downloads ggplot2 once; library() loads it, and a first plot shows it works. Installing prints a lot of progress lines; that is normal.",
        "ggplot2-getting-started--installing.R",
        "/assets/graphics/ggplot2-getting-started--installing.png"
    ),
    ex!(
        "ggplot2: Getting started",
        "Loading",
        "In a new session, library(ggplot2) first: without it R stops with: could not find function \"ggplot\". Here geom_bar() counts the cars per number of cylinders.",
        "ggplot2-getting-started--loading.R",
        "/assets/graphics/ggplot2-getting-started--loading.png"
    ),
    ex!(
        "ggplot2: Getting started",
        "The tidyverse",
        "library(tidyverse) loads ggplot2 and its companions at once, and lists them in the Console. mpg is a data set that comes with ggplot2: 234 cars, counted here by kind.",
        "ggplot2-getting-started--the-tidyverse.R",
        "/assets/graphics/ggplot2-getting-started--the-tidyverse.png"
    ),
    ex!(
        "ggplot2: The three parts",
        "Data",
        "A small data frame, one row per person, is the data; geom_col() draws each row's points as a bar.",
        "ggplot2-the-three-parts--data.R",
        "/assets/graphics/ggplot2-the-three-parts--data.png"
    ),
    ex!(
        "ggplot2: The three parts",
        "Mapping with aes()",
        "aes() puts petal length along the bottom, petal width up the side, and gives each kind of flower its own colour, with a legend made for you.",
        "ggplot2-the-three-parts--mapping-with-aes.R",
        "/assets/graphics/ggplot2-the-three-parts--mapping-with-aes.png"
    ),
    ex!(
        "ggplot2: The three parts",
        "Drawing with geoms",
        "The same data and aes() could give dots or bars; geom_boxplot() draws one box per number of cylinders.",
        "ggplot2-the-three-parts--drawing-with-geoms.R",
        "/assets/graphics/ggplot2-the-three-parts--drawing-with-geoms.png"
    ),
    ex!(
        "ggplot2: Adding layers",
        "Titles",
        "labs() names everything at once: the title, both axes, and the legend (colour = \"Cylinders\").",
        "ggplot2-adding-layers--titles.R",
        "/assets/graphics/ggplot2-adding-layers--titles.png"
    ),
    ex!(
        "ggplot2: Adding layers",
        "Themes",
        "theme_minimal() drops the grey background for a plain white one; the dots stay the same.",
        "ggplot2-adding-layers--themes.R",
        "/assets/graphics/ggplot2-adding-layers--themes.png"
    ),
    ex!(
        "ggplot2: Adding layers",
        "Panels per group",
        "facet_wrap(~ Species) draws one small plot per kind of flower, all with the same axes so they compare fairly.",
        "ggplot2-adding-layers--panels-per-group.R",
        "/assets/graphics/ggplot2-adding-layers--panels-per-group.png"
    ),
    ex!(
        "ggplot2: Adding layers",
        "Saving",
        "Keep the plot in p, show it by typing p, then ggsave() writes it to cars.png in your working folder, 6 by 4 inches.",
        "ggplot2-adding-layers--saving.R",
        "/assets/graphics/ggplot2-adding-layers--saving.png"
    ),
    ex!(
        "ggplot2",
        "Statistical Functions",
        "stat_bin() is the stat behind geom_histogram(): written out, it draws the same histogram of miles per gallon.",
        "ggplot2--statistical-functions.R",
        "/assets/graphics/ggplot2--statistical-functions.png"
    ),
    ex!(
        "ggplot2: Statistical Functions",
        "stat_bin()",
        "The daily temperatures in airquality, sorted into 15 bins; the height of each bar is how many days fell in that bin. geom_histogram(bins = 15) draws exactly the same.",
        "ggplot2-statistical-functions--stat-bin.R",
        "/assets/graphics/ggplot2-statistical-functions--stat-bin.png"
    ),
    ex!(
        "ggplot2: Statistical Functions",
        "stat_count()",
        "mpg comes with ggplot2: 234 cars. stat_count() counts the cars of each kind and draws a bar per kind, just like geom_bar().",
        "ggplot2-statistical-functions--stat-count.R",
        "/assets/graphics/ggplot2-statistical-functions--stat-count.png"
    ),
    ex!(
        "ggplot2: Statistical Functions",
        "stat_density()",
        "The same temperatures as a smooth curve instead of bars: where the curve is high, many days had that temperature.",
        "ggplot2-statistical-functions--stat-density.R",
        "/assets/graphics/ggplot2-statistical-functions--stat-density.png"
    ),
    ex!(
        "ggplot2: Statistical Functions",
        "stat_bin2d() / stat_binhex()",
        "diamonds comes with ggplot2: almost 54,000 diamonds. Too many dots would hide each other, so the plot is cut into tiles and each tile coloured by how many diamonds fall in it. Run both lines: the second, with hexagons, replaces the first in the Plots pane, and is the one shown here.",
        "ggplot2-statistical-functions--stat-bin2d.R",
        "/assets/graphics/ggplot2-statistical-functions--stat-bin2d.png"
    ),
    ex!(
        "ggplot2: Statistical Functions",
        "stat_ydensity()",
        "A violin per number of cylinders: the wider the violin, the more cars have that miles per gallon.",
        "ggplot2-statistical-functions--stat-ydensity.R",
        "/assets/graphics/ggplot2-statistical-functions--stat-ydensity.png"
    ),
    ex!(
        "ggplot2: Statistical Functions",
        "stat_summary()",
        "Grey dots are the cars; stat_summary() works out the mean miles per gallon of each group and draws it as a big red dot.",
        "ggplot2-statistical-functions--stat-summary.R",
        "/assets/graphics/ggplot2-statistical-functions--stat-summary.png"
    ),
    ex!(
        "ggplot2: Statistical Functions",
        "stat_smooth()",
        "method = \"lm\" draws the straight line that fits the dots best; the grey band shows how sure that line is. formula = y ~ x just says: y explained by x.",
        "ggplot2-statistical-functions--stat-smooth.R",
        "/assets/graphics/ggplot2-statistical-functions--stat-smooth.png"
    ),
    ex!(
        "ggplot2: Statistical Functions",
        "stat_quantile()",
        "Three lines: a quarter of the cars lie below the lowest, half below the middle one, three quarters below the top one. quantreg is an extra package that stat_quantile() needs.",
        "ggplot2-statistical-functions--stat-quantile.R",
        "/assets/graphics/ggplot2-statistical-functions--stat-quantile.png"
    ),
    ex!(
        "ggplot2: Statistical Functions",
        "stat_sum()",
        "Highway miles per gallon by cylinders. Many cars share the same spot; stat_sum() draws a bigger dot where more cars sit, and the legend n says how many.",
        "ggplot2-statistical-functions--stat-sum.R",
        "/assets/graphics/ggplot2-statistical-functions--stat-sum.png"
    ),
    ex!(
        "ggplot2: Statistical Functions",
        "stat_boxplot()",
        "stat_boxplot() works out the middle, the box and the whiskers for each group, and draws the box plot from them, as geom_boxplot() does.",
        "ggplot2-statistical-functions--stat-boxplot.R",
        "/assets/graphics/ggplot2-statistical-functions--stat-boxplot.png"
    ),
    ex!(
        "ggplot2: Statistical Functions",
        "stat_contour()",
        "faithfuld comes with ggplot2: how often the Old Faithful geyser has each waiting time and eruption length. Like height lines on a map, the rings circle the most common combinations.",
        "ggplot2-statistical-functions--stat-contour.R",
        "/assets/graphics/ggplot2-statistical-functions--stat-contour.png"
    ),
    ex!(
        "ggplot2: Statistical Functions",
        "stat_function()",
        "No data at all: stat_function() works out dnorm(), the bell curve, for x from -4 to 4 and draws it.",
        "ggplot2-statistical-functions--stat-function.R",
        "/assets/graphics/ggplot2-statistical-functions--stat-function.png"
    ),
    ex!(
        "ggplot2: Statistical Functions",
        "stat_qq()",
        "Each dot compares one car's miles per gallon to where it would be if the values followed a bell curve. Dots close to the line mean they nearly do.",
        "ggplot2-statistical-functions--stat-qq.R",
        "/assets/graphics/ggplot2-statistical-functions--stat-qq.png"
    ),
    ex!(
        "ggplot2: Statistical Functions",
        "stat_ecdf()",
        "The line climbs from 0 to 1: at each miles per gallon it shows the share of cars with that value or less. At 20 it is about half.",
        "ggplot2-statistical-functions--stat-ecdf.R",
        "/assets/graphics/ggplot2-statistical-functions--stat-ecdf.png"
    ),
    ex!(
        "ggplot2: Statistical Functions",
        "stat_ellipse()",
        "An ellipse around each kind of flower, drawn round where most of its dots lie.",
        "ggplot2-statistical-functions--stat-ellipse.R",
        "/assets/graphics/ggplot2-statistical-functions--stat-ellipse.png"
    ),
    ex!(
        "ggplot2: Statistical Functions",
        "stat_identity()",
        "The points are drawn as they are, with no counting or working out: each bar is exactly as tall as the number in the table.",
        "ggplot2-statistical-functions--stat-identity.R",
        "/assets/graphics/ggplot2-statistical-functions--stat-identity.png"
    ),
    ex!(
        "Scatterplot",
        "Functions",
        "The three core functions together: ggplot() with the data, aes() for the axes, and geom_point() for the dots.",
        "scatterplot--functions.R",
        "/assets/graphics/scatterplot--functions.png"
    ),
    ex!(
        "Scatterplot: Functions",
        "ggplot()",
        "ggplot() with the data and aes() alone: a frame with the axes and their numbers, but no dots yet. No geom, nothing drawn.",
        "scatterplot-functions--ggplot.R",
        "/assets/graphics/scatterplot-functions--ggplot.png"
    ),
    ex!(
        "Scatterplot: Functions",
        "aes()",
        "aes() puts weight along the bottom and miles per gallon up the side, and also colours each dot by horsepower: dark for weak cars, light for strong ones.",
        "scatterplot-functions--aes.R",
        "/assets/graphics/scatterplot-functions--aes.png"
    ),
    ex!(
        "Scatterplot: Functions",
        "geom_point()",
        "geom_point() draws one dot per car. colour and size, given outside aes(), set one colour and size for all the dots.",
        "scatterplot-functions--geom-point.R",
        "/assets/graphics/scatterplot-functions--geom-point.png"
    ),
    ex!(
        "Scatterplot: Functions",
        "geom_smooth()",
        "method = \"loess\" draws a curve that bends with the dots; the grey band shows how sure the curve is.",
        "scatterplot-functions--geom-smooth.R",
        "/assets/graphics/scatterplot-functions--geom-smooth.png"
    ),
    ex!(
        "Scatterplot: Functions",
        "geom_jitter()",
        "mpg comes with ggplot2: 234 cars. Many share a number of cylinders and highway miles; jitter moves each dot a little sideways so you can see them all. set.seed(1) makes the random moves the same every time.",
        "scatterplot-functions--geom-jitter.R",
        "/assets/graphics/scatterplot-functions--geom-jitter.png"
    ),
    ex!(
        "Scatterplot: Functions",
        "geom_count() / geom_bin2d()",
        "geom_count() on city against highway miles: where many cars share a spot, the dot is bigger. For geom_bin2d(), see its own link below.",
        "scatterplot-functions--geom-count.R",
        "/assets/graphics/scatterplot-functions--geom-count.png"
    ),
    ex!(
        "Scatterplot: Functions",
        "labs() / theme_*()",
        "labs() writes the title and the axis names, and theme_bw() gives a white background with a thin frame.",
        "scatterplot-functions--labs-theme.R",
        "/assets/graphics/scatterplot-functions--labs-theme.png"
    ),
    ex!(
        "Scatterplot: Functions",
        "stat_smooth()",
        "The same as geom_smooth(), written as a stat: here method = \"lm\" for a straight line.",
        "scatterplot-functions--stat-smooth.R",
        "/assets/graphics/scatterplot-functions--stat-smooth.png"
    ),
    ex!(
        "Scatterplot: Functions",
        "geom_quantile()",
        "Three lines: a tenth of the cars lie below the lowest, half below the middle one, nine tenths below the top one. It needs the package quantreg.",
        "scatterplot-functions--geom-quantile.R",
        "/assets/graphics/scatterplot-functions--geom-quantile.png"
    ),
    ex!(
        "Scatterplot: Functions",
        "geom_count()",
        "City against highway miles per gallon. Where many cars share a spot, the dot is bigger; the legend n says how many.",
        "scatterplot-functions--geom-count.R",
        "/assets/graphics/scatterplot-functions--geom-count.png"
    ),
    ex!(
        "Scatterplot: Functions",
        "geom_bin2d() / geom_hex()",
        "diamonds comes with ggplot2: almost 54,000 diamonds. The plot is cut into squares, each coloured by how many diamonds fall in it: light means many.",
        "scatterplot-functions--geom-bin2d.R",
        "/assets/graphics/scatterplot-functions--geom-bin2d.png"
    ),
    ex!(
        "Scatterplot: Functions",
        "position = \"jitter\"",
        "The same as geom_jitter(): geom_point() with position = \"jitter\" moves the dots a little at random. Without width, it moves them in both directions.",
        "scatterplot-functions--position-jitter.R",
        "/assets/graphics/scatterplot-functions--position-jitter.png"
    ),
    ex!(
        "Scatterplot: Functions",
        "annotate()",
        "annotate() adds things at places you give yourself: a pale red box around the three heaviest cars, and a text above it.",
        "scatterplot-functions--annotate.R",
        "/assets/graphics/scatterplot-functions--annotate.png"
    ),
    ex!(
        "Scatterplot: Functions",
        "geom_text() / geom_label()",
        "A label with the car's name on each of the first eight cars. nudge_y = 0.5 lifts the labels a little above their dots. Two labels collide at the right: a common problem with many labels.",
        "scatterplot-functions--geom-text.R",
        "/assets/graphics/scatterplot-functions--geom-text.png"
    ),
    ex!(
        "Scatterplot: Functions",
        "geom_hline() / geom_vline() / geom_abline()",
        "A red line across at 20 miles per gallon, a dashed line up at 3 (3,000 lb), and a blue line that falls 5.3 miles for every 1,000 lb, starting at 37.3: the best straight line for these cars.",
        "scatterplot-functions--reference-lines.R",
        "/assets/graphics/scatterplot-functions--reference-lines.png"
    ),
    ex!(
        "Scatterplot: Functions",
        "geom_rug()",
        "Small ticks along both axes, one per car: where the ticks crowd together, many cars have that weight or that miles per gallon.",
        "scatterplot-functions--geom-rug.R",
        "/assets/graphics/scatterplot-functions--geom-rug.png"
    ),
    ex!(
        "Scatterplot: Functions",
        "geom_segment() / geom_curve()",
        "A small data frame holds the start (x, y) and the end (xend, yend). geom_segment() joins them with a straight red line, geom_curve() with a bent blue one.",
        "scatterplot-functions--geom-segment.R",
        "/assets/graphics/scatterplot-functions--geom-segment.png"
    ),
    ex!(
        "Scatterplot: Functions",
        "scale_x_log10() / scale_y_log10()",
        "Carat against price for 54,000 diamonds, both on log scales: each step along an axis multiplies the value, and the bent cloud becomes nearly straight. alpha = 0.05 makes the dots very see-through.",
        "scatterplot-functions--scale-log10.R",
        "/assets/graphics/scatterplot-functions--scale-log10.png"
    ),
    ex!(
        "Scatterplot: Functions",
        "scale_x_continuous() / scale_y_continuous()",
        "name gives the axes their titles, breaks puts a number at every whole 1,000 lb, and limits makes the side run from 0 to 40.",
        "scatterplot-functions--scale-continuous.R",
        "/assets/graphics/scatterplot-functions--scale-continuous.png"
    ),
    ex!(
        "Scatterplot: Functions",
        "scale_colour_gradient() / scale_colour_manual()",
        "scale_colour_manual() gives each number of cylinders the colour you pick: green for 4, orange for 6, red for 8.",
        "scatterplot-functions--scale-colour.R",
        "/assets/graphics/scatterplot-functions--scale-colour.png"
    ),
    ex!(
        "Scatterplot: Functions",
        "coord_flip()",
        "The same plot turned: weight now runs up the side and miles per gallon along the bottom.",
        "scatterplot-functions--coord-flip.R",
        "/assets/graphics/scatterplot-functions--coord-flip.png"
    ),
    ex!(
        "Scatterplot: Functions",
        "coord_fixed()",
        "Sepal and petal length are both in centimetres. coord_fixed() makes one centimetre as long on both axes, so the picture does not stretch either way.",
        "scatterplot-functions--coord-fixed.R",
        "/assets/graphics/scatterplot-functions--coord-fixed.png"
    ),
    ex!(
        "Scatterplot: Functions",
        "coord_cartesian()",
        "coord_cartesian(xlim = c(2, 4)) zooms in on cars between 2,000 and 4,000 lb. The trend line is still worked out from all 32 cars.",
        "scatterplot-functions--coord-cartesian.R",
        "/assets/graphics/scatterplot-functions--coord-cartesian.png"
    ),
    ex!(
        "Scatterplot: Functions",
        "theme()",
        "theme() changes single parts: a big bold title, a white background, and light grey grid lines.",
        "scatterplot-functions--theme.R",
        "/assets/graphics/scatterplot-functions--theme.png"
    ),
    ex!(
        "Scatterplot: Functions",
        "theme_minimal() / theme_bw() / theme_classic()",
        "theme_classic() gives the look of a printed chart: no grid, no background, plain axis lines.",
        "scatterplot-functions--theme-presets.R",
        "/assets/graphics/scatterplot-functions--theme-presets.png"
    ),
    ex!(
        "Scatterplot: Functions",
        "element_text() / element_line() / element_rect() / element_blank()",
        "Inside theme(): element_text() makes the axis titles blue and big, element_line() draws black axis lines, element_rect() colours the background, and element_blank() removes the grid.",
        "scatterplot-functions--elements.R",
        "/assets/graphics/scatterplot-functions--elements.png"
    ),
    ex!(
        "Scatterplot: Functions",
        "labs() / ggtitle() / xlab() / ylab()",
        "ggtitle(), xlab() and ylab() each set one text; labs() could set all three at once.",
        "scatterplot-functions--titles.R",
        "/assets/graphics/scatterplot-functions--titles.png"
    ),
    ex!(
        "Scatterplot: Functions",
        "facet_wrap()",
        "One small panel per number of cylinders, all with the same axes.",
        "scatterplot-functions--facet-wrap.R",
        "/assets/graphics/scatterplot-functions--facet-wrap.png"
    ),
    ex!(
        "Scatterplot: Functions",
        "facet_grid()",
        "A grid of panels: rows by drive (4 = four-wheel, f = front, r = rear), columns by number of cylinders. Empty panels are combinations no car has.",
        "scatterplot-functions--facet-grid.R",
        "/assets/graphics/scatterplot-functions--facet-grid.png"
    ),
    ex!(
        "ggplot2: Statistical Functions",
        "stat_align()",
        "Two shops whose sales were noted at different x values. stat_align() works out both at the same places, so the areas stack neatly; geom_area() uses it already.",
        "ggplot2-statistical-functions--stat-align.R",
        "/assets/graphics/ggplot2-statistical-functions--stat-align.png"
    ),
    ex!(
        "ggplot2: Statistical Functions",
        "stat_connect()",
        "Six months of sales joined by steps: connection = \"hv\" goes across first, then up or down.",
        "ggplot2-statistical-functions--stat-connect.R",
        "/assets/graphics/ggplot2-statistical-functions--stat-connect.png"
    ),
    ex!(
        "ggplot2: Statistical Functions",
        "stat_contour_filled()",
        "faithfuld comes with ggplot2: a grid of how common each eruption length and waiting time is. Each band gets its own colour; yellow is where eruptions are most common.",
        "ggplot2-statistical-functions--stat-contour-filled.R",
        "/assets/graphics/ggplot2-statistical-functions--stat-contour-filled.png"
    ),
    ex!(
        "ggplot2: Statistical Functions",
        "stat_density_2d()",
        "faithful comes with R: 272 eruptions of the Old Faithful geyser. The rings close in on the two places where the grey dots crowd together.",
        "ggplot2-statistical-functions--stat-density-2d.R",
        "/assets/graphics/ggplot2-statistical-functions--stat-density-2d.png"
    ),
    ex!(
        "ggplot2: Statistical Functions",
        "stat_density_2d_filled()",
        "The same eruptions, worked out from the dots themselves and drawn as filled bands: the brighter, the more eruptions.",
        "ggplot2-statistical-functions--stat-density-2d-filled.R",
        "/assets/graphics/ggplot2-statistical-functions--stat-density-2d-filled.png"
    ),
    ex!(
        "ggplot2: Statistical Functions",
        "stat_manual()",
        "middle() is a function written here: it returns the average weight and miles of a group. stat_manual() runs it for each number of cylinders and draws a big cross at each middle.",
        "ggplot2-statistical-functions--stat-manual.R",
        "/assets/graphics/ggplot2-statistical-functions--stat-manual.png"
    ),
    ex!(
        "ggplot2: Statistical Functions",
        "stat_qq_line()",
        "The miles per gallon of the 32 cars as a Q-Q plot, with the red reference line. The dots stay close to it, bending away only at the ends.",
        "ggplot2-statistical-functions--stat-qq-line.R",
        "/assets/graphics/ggplot2-statistical-functions--stat-qq-line.png"
    ),
    ex!(
        "ggplot2: Statistical Functions",
        "stat_sf()",
        "The sf package comes with a map of the 100 counties of North Carolina. Each county is filled by its area; coord_sf() keeps the map's shape right.",
        "ggplot2-statistical-functions--stat-sf.R",
        "/assets/graphics/ggplot2-statistical-functions--stat-sf.png"
    ),
    ex!(
        "ggplot2: Statistical Functions",
        "stat_sf_coordinates()",
        "The same counties, with a red dot inside each one. st_transform() first moves the map onto a flat grid, so the dots land where they should.",
        "ggplot2-statistical-functions--stat-sf-coordinates.R",
        "/assets/graphics/ggplot2-statistical-functions--stat-sf-coordinates.png"
    ),
    ex!(
        "ggplot2: Statistical Functions",
        "stat_summary_2d()",
        "diamonds comes with ggplot2: almost 54,000 diamonds. Each square is coloured by the mean price of the diamonds in it: light means expensive.",
        "ggplot2-statistical-functions--stat-summary-2d.R",
        "/assets/graphics/ggplot2-statistical-functions--stat-summary-2d.png"
    ),
    ex!(
        "ggplot2: Statistical Functions",
        "stat_summary_bin()",
        "Engine size cut into 8 bins; each bar is as tall as the mean highway miles of the cars in that bin, over the grey dots of every car.",
        "ggplot2-statistical-functions--stat-summary-bin.R",
        "/assets/graphics/ggplot2-statistical-functions--stat-summary-bin.png"
    ),
    ex!(
        "ggplot2: Statistical Functions",
        "stat_summary_hex()",
        "The same diamonds in hexagons, each coloured by the mean price of the diamonds in it. It needs the package hexbin.",
        "ggplot2-statistical-functions--stat-summary-hex.R",
        "/assets/graphics/ggplot2-statistical-functions--stat-summary-hex.png"
    ),
    ex!(
        "ggplot2: Statistical Functions",
        "stat_unique()",
        "Many cars share a number of cylinders and highway miles. stat = \"unique\" draws each spot once, so every pale dot is equally pale, however many cars are behind it.",
        "ggplot2-statistical-functions--stat-unique.R",
        "/assets/graphics/ggplot2-statistical-functions--stat-unique.png"
    ),
];

/// A piece of an example's code and what it does.
type Part = (&'static str, &'static str);

/// An example explained part by part under its code, and what to see in
/// its picture (pde 2026-12-19: the ggplot2 examples).
struct Explained {
    page: &'static str,
    tile: &'static str,
    parts: &'static [Part],
    reading: Option<&'static str>,
}

const EXPLAINED: &[Explained] = &[
    Explained {
        page: "Graphics",
        tile: "ggplot2",
        parts: &[
    (
        "library(ggplot2)",
        "Loads the ggplot2 package, so its functions are ready. Needed once in every R session; install.packages(\"ggplot2\") must have installed it once before.",
    ),
    (
        "ggplot(mtcars, ...)",
        "Starts a plot from the data set mtcars, which comes with R: 32 cars, one row each. ggplot() on its own draws only an empty frame; the layers after it draw the data.",
    ),
    (
        "aes(x = wt, y = mpg, ...)",
        "Says which column goes where: wt, the weight in thousands of pounds, along the bottom, and mpg, the miles per gallon, up the side.",
    ),
    (
        "colour = factor(cyl)",
        "Also inside aes(): colours each dot by its number of cylinders, 4, 6 or 8. factor() makes R treat these numbers as three groups, so you get three clear colours and a legend with three entries. Without it, ggplot2 sees cyl as a measurement and shades the dots from dark to light blue.",
    ),
    (
        "+",
        "Adds the next layer to the plot. It must end the line; put at the start of the next line, R thinks the plot is finished and the layer is lost.",
    ),
    (
        "geom_point(size = 3)",
        "The layer that draws: one dot per car, at the place aes() gave it. size = 3 makes the dots bigger than usual, so the colours are easy to tell apart.",
    ),
        ],
        reading: Some("The dots run downhill: heavier cars go fewer miles per gallon. The colours sort them too: the 11 four-cylinder cars are light and go far, the 14 eight-cylinder cars are heavy and go least."),
    },
    Explained {
        page: "ggplot2",
        tile: "Getting started",
        parts: &[
            ("install.packages(\"ggplot2\")", "Downloads ggplot2 from the internet onto your computer. Do this once; it prints many lines while it works. Run it again only to get a newer version."),
            ("# once", "A comment: R skips everything after #. It is there to remind you that this line is needed only once."),
            ("library(ggplot2)", "Loads the installed package, so its functions are ready. Needed in every new R session, at the top of your script."),
            ("ggplot(mtcars, aes(x = mpg))", "Starts a plot from mtcars, 32 cars that come with R, with miles per gallon along the bottom. A histogram needs only x: ggplot2 counts the cars itself for the height."),
            ("geom_histogram(bins = 10)", "Draws the histogram, sorting the cars into 10 bars by their miles per gallon. Without bins, ggplot2 uses 30 and says so in a message."),
        ],
        reading: Some("Most cars go between 15 and 25 miles per gallon, and a few light ones go above 30: the values run from 10.4 to 33.9."),
    },
    Explained {
        page: "ggplot2",
        tile: "The three parts",
        parts: &[
            ("library(ggplot2)", "Loads the ggplot2 package, so its functions are ready. Needed once in every R session."),
            ("mtcars", "Part one, the data: a data frame, one row per car. ggplot() always takes the data first."),
            ("aes(x = hp, y = mpg)", "Part two, the mapping: horsepower along the bottom, miles per gallon up the side. Column names are written bare, without quotes and without mtcars$."),
            ("+", "Adds the next layer. It must end the line: put at the start of the next line, R thinks the plot is finished and the layer is lost."),
            ("geom_point()", "Part three, the geom: it draws one dot per row, where aes() says. Leave it out and you get the frame with axes, but no dots."),
        ],
        reading: Some("The dots run downhill: the more horsepower, the fewer miles per gallon, from about 30 at 52 hp down to about 15 at 335 hp."),
    },
    Explained {
        page: "ggplot2",
        tile: "Adding layers",
        parts: &[
            ("library(ggplot2)", "Loads the ggplot2 package, so its functions are ready. Needed once in every R session."),
            ("ggplot(mtcars, aes(x = wt, y = mpg))", "The data and the mapping: weight along the bottom, miles per gallon up the side."),
            ("geom_point(colour = \"blue\")", "Draws the dots, all blue. colour sits outside aes() here, so it is one fixed colour, not taken from a column."),
            ("labs(title = ..., x = ..., y = ...)", "Writes the title and gives the axes plain names instead of wt and mpg."),
            ("facet_wrap(~ cyl)", "Splits the plot into one small panel per number of cylinders, 4, 6 and 8. The ~ means \"by\": by cyl."),
            ("+", "Adds the next layer. It must end the line: put at the start of the next line, R thinks the plot is finished and the layer is lost."),
        ],
        reading: Some("Each panel holds one group of cars on the same scales, so you see at once that 8-cylinder cars are the heaviest and go the fewest miles."),
    },
    Explained {
        page: "ggplot2: Getting started",
        tile: "Installing",
        parts: &[
            ("install.packages(\"ggplot2\")", "Downloads ggplot2 and the packages it needs onto your computer. Once is enough; the quotes are needed, because the package is not there yet."),
            ("library(ggplot2)", "Loads it into this R session. Here the name needs no quotes."),
            ("ggplot(...) + geom_point()", "A first small plot, to see that the install worked: weight against miles per gallon for the cars in mtcars."),
        ],
        reading: None,
    },
    Explained {
        page: "ggplot2: Getting started",
        tile: "Loading",
        parts: &[
            ("library(ggplot2)", "Loads ggplot2. Start every script with it: R forgets loaded packages when you restart it."),
            ("aes(x = factor(cyl))", "Only an x: the number of cylinders. factor() makes 4, 6 and 8 three groups, so each gets its own bar with a label."),
            ("geom_bar()", "Counts the rows in each group and draws one bar per group, as tall as its count. You give no y: geom_bar() works it out."),
        ],
        reading: Some("There are 11 cars with 4 cylinders, 7 with 6 and 14 with 8."),
    },
    Explained {
        page: "ggplot2: Getting started",
        tile: "The tidyverse",
        parts: &[
            ("install.packages(\"tidyverse\")", "Downloads the whole set at once: ggplot2 plus packages to read, tidy and change data. It takes a while; once is enough."),
            ("library(tidyverse)", "Loads the core of the set. The Console lists what it loaded, and may list conflicts: functions with the same name as one in R itself. That list is normal, not an error."),
            ("ggplot(mpg, aes(x = class))", "mpg is a data set that comes with ggplot2: 234 cars, with their kind in the column class."),
            ("geom_bar()", "Counts the cars of each kind and draws a bar for each."),
        ],
        reading: Some("SUVs are the biggest group with 62 cars, two-seaters the smallest with 5."),
    },
    Explained {
        page: "ggplot2: The three parts",
        tile: "Data",
        parts: &[
            ("library(ggplot2)", "Loads the ggplot2 package, so its functions are ready. Needed once in every R session."),
            ("data.frame(name = ..., points = ...)", "Makes a small table: one row per person, a column of names and a column of points. ggplot2 always wants its data in a data frame like this."),
            ("scores <-", "Keeps the table under the name scores."),
            ("aes(x = name, y = points)", "The names along the bottom, the points up the side."),
            ("geom_col()", "Draws a bar for each row, as tall as the number in y. Unlike geom_bar(), it uses your numbers instead of counting rows."),
        ],
        reading: None,
    },
    Explained {
        page: "ggplot2: The three parts",
        tile: "Mapping with aes()",
        parts: &[
            ("library(ggplot2)", "Loads the ggplot2 package, so its functions are ready. Needed once in every R session."),
            ("iris", "A data set that comes with R: 150 flowers, 50 of each of three kinds, with their petals measured."),
            ("x = Petal.Length, y = Petal.Width", "Petal length along the bottom, petal width up the side."),
            ("colour = Species", "Inside aes(), so the colour comes from a column: each kind of flower gets its own colour, and ggplot2 makes the legend by itself."),
            ("geom_point()", "Draws one dot per flower."),
        ],
        reading: Some("The three kinds lie apart: setosa has small petals at the bottom left, virginica the biggest at the top right."),
    },
    Explained {
        page: "ggplot2: The three parts",
        tile: "Drawing with geoms",
        parts: &[
            ("library(ggplot2)", "Loads the ggplot2 package, so its functions are ready. Needed once in every R session."),
            ("aes(x = factor(cyl), y = mpg)", "Cylinders along the bottom, as three groups thanks to factor(), and miles per gallon up the side."),
            ("geom_boxplot()", "Draws one box per group instead of dots. Swap it for geom_point() and the same data and aes() give dots: the geom alone decides the kind of chart."),
        ],
        reading: Some("The thick line in each box is the middle value: 26 miles per gallon for 4 cylinders, 19.7 for 6 and 15.2 for 8."),
    },
    Explained {
        page: "ggplot2: Adding layers",
        tile: "Titles",
        parts: &[
            ("colour = factor(cyl)", "In aes(): colours the dots by number of cylinders, which makes a legend."),
            ("geom_point()", "Draws the dots."),
            ("labs(title = ...)", "The title above the plot."),
            ("x = ..., y = ...", "Plain names for the axes, with units, instead of the column names wt and mpg."),
            ("colour = \"Cylinders\"", "Inside labs(), this names the legend; without it the legend is called factor(cyl)."),
        ],
        reading: None,
    },
    Explained {
        page: "ggplot2: Adding layers",
        tile: "Themes",
        parts: &[
            ("ggplot(...) + geom_point()", "An ordinary scatterplot of weight and miles per gallon."),
            ("theme_minimal()", "Changes the whole look: a white background and light grid lines instead of ggplot2's grey. The data stays exactly the same. Others to try: theme_bw(), theme_classic()."),
        ],
        reading: None,
    },
    Explained {
        page: "ggplot2: Adding layers",
        tile: "Panels per group",
        parts: &[
            ("aes(x = Sepal.Length, y = Sepal.Width)", "Sepal length and width of the 150 iris flowers. Sepals are the small green leaves under the petals."),
            ("geom_point()", "One dot per flower."),
            ("facet_wrap(~ Species)", "One panel per kind of flower, side by side. All panels share the same axes, so you can compare them by eye."),
        ],
        reading: Some("Setosa sits apart: shorter but wider sepals than the other two kinds."),
    },
    Explained {
        page: "ggplot2: Adding layers",
        tile: "Saving",
        parts: &[
            ("p <- ggplot(...) + geom_point()", "Keeps the plot under the name p instead of showing it. Nothing appears yet."),
            ("p", "Typing the name shows the plot in the Plots pane."),
            ("ggsave(\"cars.png\", p, ...)", "Saves p as a file called cars.png, in your working folder; getwd() tells you which folder that is. The ending decides the kind of file: .png for a picture, .pdf for a PDF."),
            ("width = 6, height = 4", "The size in inches. Without them, ggsave() uses the size of your Plots pane, so the file changes when you resize the pane."),
        ],
        reading: None,
    },
];

fn explained(page: &str, tile: &str) -> Option<&'static Explained> {
    EXPLAINED.iter().find(|x| x.page == page && x.tile == tile)
}

pub(crate) fn example(page: &str, tile: &str) -> Option<&'static PlotExample> {
    EXAMPLES.iter().find(|e| e.page == page && e.tile == tile)
}

/// The tile's "Example in R code" link and its modal: the sentence, the
/// code, and the picture. Nothing for a tile without an example.
#[component]
pub fn PlotExampleLink(page: String, tile: &'static str) -> Element {
    let mut open = use_signal(|| false);
    if example(&page, tile).is_none() {
        return rsx! {};
    }
    rsx! {
        button {
            class: "link link-primary self-start text-sm",
            aria_label: "Example of {tile} in R code",
            onclick: move |_| open.set(true),
            "Example in R code"
        }
        if open() {
            InfoModal {
                title: "{tile}: example in R code",
                long: true,
                onclose: move |_| open.set(false),
                // One column, spanning the modal's two: the code needs the
                // full width, and the picture reads best under it.
                PlotExampleBody { page: page.clone(), tile }
            }
        }
    }
}

/// An example's sentence, code, parts, picture and reading, in one column
/// spanning a long modal's two: the code needs the full width, and the
/// picture reads best under it. Also used by the function modals on the
/// scatter plot's Functions page (scatter_functions.rs).
#[component]
pub(crate) fn PlotExampleBody(page: String, tile: &'static str) -> Element {
    let Some(e) = example(&page, tile) else {
        return rsx! {};
    };
    let x = explained(&page, tile);
    let explained = x.map_or(&[][..], |x| x.parts);
    let read = x.and_then(|x| x.reading);
    rsx! {
        div { class: "[column-span:all]",
            p { class: "mb-2 text-sm", "{e.says}" }
            pre { class: "overflow-x-auto rounded bg-base-200 px-3 py-2 font-mono text-xs",
                code { "{e.code.trim_end()}" }
            }
            if !explained.is_empty() {
                h4 { class: "mt-4 mb-2 text-lg font-semibold", "What each part does" }
                dl { class: "flex flex-col gap-2",
                    for (i , (piece , what)) in explained.iter().enumerate() {
                        div { key: "{i}", class: "flex flex-col gap-1 sm:flex-row sm:gap-4",
                            dt { class: "shrink-0 font-mono text-xs sm:w-64",
                                "{piece}"
                            }
                            dd { class: "text-sm", "{what}" }
                        }
                    }
                }
            }
            p { class: "mt-4 mb-1 text-sm text-base-content/70",
                "Type it in the Console, and this appears in the Plots pane:"
            }
            // R draws on white; the frame keeps it a picture in dark mode too.
            img {
                class: "w-full max-w-2xl rounded-box border border-base-300 bg-white",
                src: e.picture,
                alt: "The plot this code draws",
            }
            if let Some(read) = read {
                h4 { class: "mt-4 mb-2 text-lg font-semibold", "Reading the picture" }
                p { class: "text-sm", "{read}" }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pages::graphics_topic::{subtopic_key, SUBTOPICS, TOPICS};

    /// Every tile on Graphics, on a chart's page and on a tile's own page
    /// has an example.
    #[test]
    fn every_tile_has_one() {
        for s in SUBTOPICS {
            for (name, _) in s.tiles {
                let page = subtopic_key(s.page, s.tile);
                assert!(example(&page, name).is_some(), "{page} / {name}");
            }
        }
        for x in EXPLAINED {
            assert!(
                example(x.page, x.tile).is_some(),
                "explained {} / {}",
                x.page,
                x.tile
            );
        }
        for t in TOPICS {
            assert!(
                example("Graphics", t.name).is_some(),
                "Graphics / {}",
                t.name
            );
            for (name, _) in t.tiles {
                assert!(example(t.name, name).is_some(), "{} / {name}", t.name);
            }
        }
    }
}
