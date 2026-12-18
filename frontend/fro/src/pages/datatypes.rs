//! R's datatypes as tiles: the four basic types, then the structures
//! built from them. Written for beginners. Static content, no backend call.
use crate::app::Route;
use crate::components::{InfoButton, InfoModal, INFO_PARA_CLASS};
use crate::pages::conversion::ConversionLink;
use crate::pages::datatype_topic::slug;
use crate::pages::examples::{Example, ExampleList, ExamplesLink};
use crate::pages::tile_info::info;
use crate::pages::when_to_use::WhenToUseLink;
use dioxus::prelude::*;
use dioxus_router::{use_navigator, Link};

/// One tile: a name and one plain sentence.
#[derive(PartialEq)]
struct Datatype {
    name: &'static str,
    about: &'static str,
    /// A word in `about` drawn as a link that opens its own explainer.
    term: Option<Term>,
}

/// A word inside a tile's sentence that opens a modal explaining it.
#[derive(PartialEq)]
pub(crate) struct Term {
    word: &'static str,
    title: &'static str,
    body: &'static str,
}

const ATOMIC: &[Datatype] = &[
    Datatype {
        name: "Logical",
        about: "TRUE or FALSE. The answer to a question such as 5 > 3.",
        term: None,
    },
    Datatype {
        name: "Integer",
        about: "Whole numbers, such as 1, 2 and 3.",
        term: None,
    },
    Datatype {
        name: "Double",
        about: "Numbers with or without decimals, such as 3.5 or 10. Every number you type is a double.",
        term: None,
    },
    Datatype {
        name: "Character",
        about: "Text, written between quotes.",
        term: None,
    },
];

const STRUCTURES: &[Datatype] = &[
    Datatype {
        name: "Vector",
        about: "A row of values that all have the same type, such as the ages of everyone in a class.",
        term: None,
    },
    Datatype {
        name: "List",
        about: "A container that can hold values of different types together.",
        term: None,
    },
    Datatype {
        name: "Matrix",
        about: "A table of rows and columns in which every value has the same type.",
        term: None,
    },
    Datatype {
        name: "Array",
        about: "Like a matrix, but with more than two dimensions.",
        term: Some(Term {
            word: "dimensions",
            title: "Dimensions",
            body: DIMENSIONS_INFO,
        }),
    },
    Datatype {
        name: "Factor",
        about: "Categories, such as small, medium and large.",
        term: None,
    },
    Datatype {
        name: "Data frame",
        about: "A table in which each column can have its own type. The structure you will use most for data.",
        term: None,
    },
];

const DATATYPES_INFO: &str = r#"Everything you work with in R is a value, and every value has a type: a number, a piece of text, or TRUE or FALSE. The type decides what you can do with it. You can add numbers and take their average, but you cannot add words.

This page has two parts. The atomic types are the kinds of single value R knows. The data structures are the ways R groups those values together: in a row, in a grid, in a table, or in a bag that holds anything.

Knowing the type and the structure of your data explains most of what R does with it, and most of its error messages. When a sum fails, the numbers are often stored as text; when a plot looks odd, a category may be stored as a plain number.

Click a tile's name to open a page with more about that type, and the round info buttons for a longer explanation."#;

// The rest of the Datatypes modal is markup, after DATATYPES_INFO: its
// "table" opens a modal of its own.
const DATATYPES_CLASS_X: &str = r#"class() tells you what something is, and str() gives an overview of its structure, type and first values. When something behaves strangely, these are the first things to check."#;

const TABLE_INFO: &str = r#"In R a table of data is called a data frame. It looks like a spreadsheet: each row is one thing, such as a person, and each column is one fact about it, such as their name, age or town.

Each column is a vector, so all the values in one column are the same kind. Different columns can differ: names are text, ages are numbers, and a column of TRUE and FALSE can say whether someone answered.

All columns have the same length, so every row is complete. A value that is missing is shown as NA.

You usually get a data frame by reading a file: read.csv() reads a CSV file, and the readxl package reads Excel files. head() then shows the first rows, and str() lists the columns with their types.

Most of your work in R happens on data frames: picking rows and columns, adding new columns, counting, averaging and plotting."#;

const ATOMIC_INFO: &str = r#"Atomic types are the smallest building blocks in R: the kinds of single value it knows. There are four you will use. Logical is TRUE or FALSE. Integer is a whole number. Double is any number, with or without decimals. Character is text.

They are called atomic because, like atoms, they cannot be split into smaller parts. Every vector, table and list is built from them.

A vector holds one type only. If you mix types, R changes them to the one type that can hold everything: TRUE and FALSE can become numbers, and numbers can become text, but not the other way round. So numbers and text together become all text. This often happens by accident, for example when a column of numbers in a file holds one stray word.

Every type has a way to say a value is missing: NA.

Not sure what you have? typeof() tells you the type, and the is functions, such as is.numeric() and is.character(), answer TRUE or FALSE. The as functions, such as as.numeric(), change a value to another type."#;

const CLASS_INFO: &str = r#"class() tells you what kind of thing you have. Put a name or a value between the brackets, and R answers with a word in quotes.

For the data structures it names the structure: "list", "factor", "data.frame" or "array". A matrix answers with two words, "matrix" and "array", because a matrix is a two-dimensional array.

A vector is the exception: class() does not say "vector", but the type of the values inside it. A vector of TRUE and FALSE answers "logical", whole numbers "integer", text "character", and decimal numbers "numeric", which is R's everyday word for a double.

Use it whenever something does not behave as you expect. A column of numbers that will not add up often turns out to be "character" or "factor", and class() shows that at once. For a data frame, str() shows the class of every column in one go.

The class is what decides how R treats the values: print(), summary() and plot() all look at it first, which is why a factor and a vector of text holding the same words give different summaries."#;

/// Examples under CLASS_INFO; every output is what R really prints.
const CLASS_EXAMPLES: &[Example] = &[
    (
        "The four basic types. A decimal number answers \"numeric\".",
        "class(TRUE)\nclass(5L)\nclass(3.5)\nclass(\"hello\")",
        "[1] \"logical\"\n[1] \"integer\"\n[1] \"numeric\"\n[1] \"character\"",
    ),
    ("A vector answers with the type of its values.", "class(c(1, 2, 3))", "[1] \"numeric\""),
    (
        "The structures answer with their own name; a matrix with two.",
        "class(list(1, \"a\"))\nclass(matrix(1:4, nrow = 2))\nclass(factor(c(\"small\", \"large\")))\nclass(data.frame(age = c(23, 31)))",
        "[1] \"list\"\n[1] \"matrix\" \"array\" \n[1] \"factor\"\n[1] \"data.frame\"",
    ),
    (
        "Numbers that will not add up: class() shows they are text.",
        "x <- c(\"1\", \"2\", \"3\")\nclass(x)\nsum(as.numeric(x))",
        "[1] \"character\"\n[1] 6",
    ),
    (
        "The same words, a different class, a different summary.",
        "sizes <- c(\"small\", \"large\", \"small\")\nsummary(sizes)\nsummary(factor(sizes))",
        "   Length     Class      Mode \n        3 character character \nlarge small \n    1     2 ",
    ),
];

const ATTRIBUTES_INFO: &str = r#"Attributes are extra pieces of information that R keeps together with a set of values, like a label tied to a box. The values themselves stay the same; the attributes tell R how to show them and what to do with them.

They are what turns plain values into a data structure. A matrix is just a row of values plus an attribute that says how many rows and columns to lay them out in. A factor is a row of whole numbers plus an attribute with the names of the groups. A data frame is a list of columns plus attributes with the column names and the row names.

The attributes you will meet most are names (a name for each value, or each column), the dimensions (rows and columns, for a matrix or an array), the levels (the groups of a factor) and the class (what kind of structure it is).

The class is the one that matters most. It is what class() shows, and it tells R how to treat the values: print() shows a data frame as a table, and summary() counts the groups of a factor, because of their class.

To see all the attributes of something, use attributes(). You rarely need to set them by hand: functions such as matrix(), factor() and data.frame() set them for you.

A common surprise: some actions drop attributes. Take one column out of a data frame, or turn a factor into text, and you get plain values back, without the names or groups they had."#;

const DIMENSIONS_INFO: &str = r#"Dimensions are the directions in which values are laid out.

A vector has one dimension: its values are in a single row. A matrix has two: rows and columns, like a table. An array can have three or more: rows, columns and layers, like a stack of tables of the same size.

To pick a value you give one position for each dimension: one for a vector, a row and a column for a matrix, and a row, a column and a layer for an array.

dim() tells you the size of each dimension, and nrow() and ncol() give the number of rows and columns.

A data frame also has rows and columns, so dim() works on it too, even though it is built differently from a matrix."#;

const DEFINITION_INFO: &str = r#"A datatype is the kind of a value: what it is, and so what R lets you do with it. 42 is a number, "Amsterdam" is text, and TRUE is a yes-or-no answer. Each is a different datatype.

R works out the datatype by itself from how you write a value. Digits make a number, quotes make text, and TRUE or FALSE make a logical. You never have to declare it first, as some other languages ask.

The datatype matters because it decides what works. You can add two numbers, but not two pieces of text, even when that text looks like a number: "5" in quotes is text, and R will refuse to add 1 to it.

In R the word is used in two ways. Strictly, a datatype is the kind of single value: logical, integer, double or character. More loosely, it also covers the structures that group values, such as a vector, a list or a data frame. This page shows both.

typeof() tells you the kind of the values, and class() tells you the structure."#;

const DIAGRAM_INFO: &str = r#"This diagram shows how R's datatypes are built from each other.

At the top are the atomic types: the kinds of single value R knows. Every vector holds values of one of them.

Each arrow points from a datatype to one that is built from it. The words on the arrows say what is added: a vector laid out in rows and columns becomes a matrix; a vector that knows its values are groups becomes a factor; a list of columns of equal length becomes a data frame.

Click a datatype's name to open its page, or click any word on an arrow to read what it means."#;

const ROWS_COLUMNS_INFO: &str = r#"A matrix lays the values of one vector out in rows and columns, like a table. Every value still has the same type, usually numbers.

R fills the grid column by column: down the first column, then down the second, and so on.

To pick a value you give its row and its column. nrow() and ncol() count the rows and the columns, and dim() gives both.

This is also why a matrix cannot hold names next to ages: one vector holds one type. For that, use a data frame."#;

const CATEGORIES_INFO: &str = r#"A factor holds values that can only be one of a few groups, such as small, medium and large, or yes and no. Each group is called a level.

Underneath it is a vector, with each value pointing at its group, but R always shows you the group names.

Because R knows they are groups, plots draw one bar per group, tables count per group, and statistical models compare the groups.

levels() lists the groups, in alphabetical order unless you set your own order. table() counts how many values fall in each group."#;

const MIXED_TYPES_INFO: &str = r#"A vector holds one type only. A list drops that rule: it can hold numbers, text and TRUE or FALSE side by side, and even whole vectors, tables and other lists.

Each part of a list can also have its own length, so one part can be a single name and the next a row of a hundred scores.

Parts usually get names, and the dollar sign takes a part out by its name.

Many R functions give their results back as a list, each result in its own named part."#;

const PER_COLUMN_INFO: &str = r#"A data frame is a list of vectors that all have the same length. Each vector is a column, so one column has one type, but the columns can differ: names as text next to ages as numbers.

Because every column has the same length, the values line up into rows: the first value of every column together is the first row, one record.

The dollar sign takes out one column, as a vector, so everything that works on vectors works on it.

This combination, the freedom of a list with the neat rows of a table, is why the data frame is R's main structure for data."#;

const VECTOR_INFO: &str = r#"A vector is a list of values in a row, like a column in a spreadsheet: the ages of five friends, for example.

You make one with c(), short for combine, and store it under a name with the arrow. That name then holds all the values at once, and length() tells you how many there are.

All the values in a vector are the same kind: all numbers, or all text. Square brackets pick a value by its position, and R starts counting at 1. Some other languages start counting at 0.

The useful part: add 1 to the vector and every value goes up by one, and mean() gives the average. You work on the whole row, not value by value.

Even a single number is a vector of one value. That is why R handles one value and a million values in the same way, and why the vector is the base of every other structure."#;

const STRUCTURES_INFO: &str = r#"A data structure is a way of grouping values. Every structure in R is built from vectors.

A vector is a row of values of one type. A matrix folds a vector into rows and columns, and an array adds layers. A factor is a vector that knows its values are groups. A list holds anything, each part its own type. A data frame is a list of columns of equal length: R's table.

Which one to use depends on your data. One measurement per person: a vector. Categories such as sizes: a factor. A table of mixed facts per person: a data frame, which is what you will use most.

class() tells you which structure something is, and str() gives a short overview: what it is, how big it is, and its first values. In RStudio the Environment pane shows the same for everything you have stored."#;

/// Titles take a fixed width so every info button sits at the same
/// distance from the left: down the page headings and the first column of
/// tiles, and down each other column of tiles. A heading is the tile width
/// plus the card's 1.5rem inner padding, so its button lines up with the
/// tiles' in the first column. Wide enough for "Data structures".
const TILE_TITLE_W: &str = "w-40 shrink-0";
const HEADING_W: &str = "w-[11.5rem] shrink-0";

#[component]
pub fn Datatypes() -> Element {
    rsx! {
        div { class: "flex flex-col gap-6",
            div { class: "flex items-center gap-2",
                h1 { class: "{HEADING_W} text-2xl font-semibold", "Datatypes" }
                InfoButton { title: "Datatypes", body: DATATYPES_INFO,
                    p { class: INFO_PARA_CLASS,
                        "Values are grouped into data structures, such as a vector or a "
                        InfoButton { title: "Table", body: TABLE_INFO, label: "table" }
                        ". Most of your work in R is choosing the right structure for your data."
                    }
                    p { class: INFO_PARA_CLASS, "{DATATYPES_CLASS_X}" }
                }
                InfoButton {
                    title: "How the datatypes fit together",
                    body: DIAGRAM_INFO,
                    label: "Diagram",
                    wide: true,
                    Diagram {}
                }
                InfoButton {
                    title: "What a datatype is",
                    body: DEFINITION_INFO,
                    label: "Definition",
                }
            }
            Section {
                title: "Atomic types",
                info: ATOMIC_INFO,
                blurb: rsx! {
                    "The four basic types every R "
                    InfoButton { title: "Vector", body: VECTOR_INFO, label: "vector" }
                    " is made of."
                },
                items: ATOMIC,
            }
            Section {
                title: "Data structures",
                info: STRUCTURES_INFO,
                blurb: rsx! {
                    "Built from the atomic types with "
                    InfoButton { title: "Attributes", body: ATTRIBUTES_INFO, label: "attributes" }
                    ". "
                    InfoButton { title: "class()", body: CLASS_INFO, label: "class()",
                        h4 { class: "mb-2 mt-2 break-after-avoid text-lg font-semibold", "Examples" }
                        ExampleList { list: CLASS_EXAMPLES }
                    }
                    " tells them apart."
                },
                items: STRUCTURES,
            }
        }
    }
}

#[component]
fn Section(
    title: &'static str,
    #[props(default)] info: Option<&'static str>,
    blurb: Element,
    items: &'static [Datatype],
) -> Element {
    rsx! {
        section { class: "flex flex-col gap-3",
            div {
                div { class: "flex items-center gap-2",
                    h2 { class: "{HEADING_W} text-xl font-semibold", "{title}" }
                    if let Some(body) = info {
                        InfoButton { title: "{title}", body }
                    }
                }
                // Colour, not opacity-70: opacity makes a stacking context, and the
                // vector link's modal would render under the tiles below.
                p { class: "text-sm text-base-content/70", {blurb} }
            }
            div { class: "grid grid-cols-1 gap-4 sm:grid-cols-2 lg:grid-cols-3",
                for d in items.iter() {
                    Tile { key: "{d.name}", d }
                }
            }
        }
    }
}

#[component]
fn Tile(d: &'static Datatype) -> Element {
    rsx! {
        div { class: "card bg-base-100 shadow-sm",
            div { class: "card-body gap-3",
                div { class: "flex items-center gap-2",
                    // The title opens the type's own page (datatype_topic.rs).
                    Link {
                        class: "{TILE_TITLE_W} card-title link link-primary",
                        to: Route::DatatypeTopic {
                            topic: slug(d.name),
                        },
                        "{d.name}"
                    }
                    if let Some(body) = info("Datatypes", d.name) {
                        InfoButton { title: d.name, body }
                    }
                }
                p { class: "text-sm",
                    TermText { text: d.about, term: d.term.as_ref() }
                }
                div { class: "mt-auto flex flex-wrap gap-x-4 gap-y-1",
                    ExamplesLink { name: d.name }
                    WhenToUseLink { name: d.name }
                    ConversionLink { name: d.name }
                }
            }
        }
    }
}

/// The term a datatype's sentence links, if any - for its topic page,
/// whose intro repeats the tile's sentence.
pub(crate) fn term_for(name: &str) -> Option<&'static Term> {
    ATOMIC
        .iter()
        .chain(STRUCTURES)
        .find(|d| d.name == name)
        .and_then(|d| d.term.as_ref())
}

/// `text` with `term`'s word drawn as a link to its explainer; plain text
/// when there is no term or the word is not in it.
#[component]
pub(crate) fn TermText(text: &'static str, term: Option<&'static Term>) -> Element {
    match term.and_then(|t| text.split_once(t.word).map(|parts| (t, parts))) {
        Some((t, (before, after))) => rsx! {
            "{before}"
            InfoButton { title: t.title, body: t.body, label: t.word }
            "{after}"
        },
        None => rsx! { "{text}" },
    }
}

/// A box in the diagram: its left edge, top edge, width, label, and whether
/// it is an atomic type (drawn in the primary colour) or a structure.
const BOX_H: i32 = 44;

/// Each box opens its datatype's own page, like the tile titles. An HTML
/// link cannot sit inside an SVG, so the box is a focusable group that
/// navigates through the router on click or Enter.
#[component]
fn DiagramBox(x: i32, y: i32, w: i32, label: &'static str, atomic: bool) -> Element {
    let nav = use_navigator();
    let go = move || {
        nav.push(Route::DatatypeTopic { topic: slug(label) });
    };
    let rect_class = if atomic {
        "fill-primary/15 stroke-primary group-hover:fill-primary/30 group-focus-visible:fill-primary/30"
    } else {
        "fill-base-200 stroke-base-content/50 group-hover:fill-base-300 group-focus-visible:fill-base-300"
    };
    rsx! {
        g {
            class: "group cursor-pointer outline-none",
            role: "link",
            tabindex: "0",
            "aria-label": "{label}",
            onclick: move |_| go(),
            onkeydown: move |e: Event<KeyboardData>| {
                if e.key() == Key::Enter {
                    go();
                }
            },
            rect {
                x: "{x}",
                y: "{y}",
                width: "{w}",
                height: "{BOX_H}",
                rx: "8",
                class: "{rect_class}",
                stroke_width: "1.5",
            }
            text {
                x: "{x + w / 2}",
                y: "{y + BOX_H / 2}",
                text_anchor: "middle",
                dominant_baseline: "central",
                class: "fill-primary font-semibold underline-offset-4 group-hover:underline group-focus-visible:underline",
                font_size: "18",
                "{label}"
            }
        }
    }
}

/// An arrow from one point to another, ending in the shared arrowhead.
#[component]
fn DiagramArrow(x1: i32, y1: i32, x2: i32, y2: i32) -> Element {
    rsx! {
        line {
            x1: "{x1}",
            y1: "{y1}",
            x2: "{x2}",
            y2: "{y2}",
            class: "stroke-base-content/60",
            stroke_width: "1.5",
            "marker-end": "url(#diagram-arrow)",
        }
    }
}

/// A word in the diagram's explainer: its title and body.
type Explainer = (&'static str, &'static str);

/// A word in the diagram that opens an explainer: an arrow's label or a
/// group's heading. `end` anchors the text's right edge at `x`. The
/// explainer is drawn by `Diagram`, outside the SVG, through `open`.
#[component]
fn DiagramLabel(
    x: i32,
    y: i32,
    text: &'static str,
    explain: Explainer,
    open: Signal<Option<Explainer>>,
    #[props(default)] end: bool,
    #[props(default)] bold: bool,
) -> Element {
    let weight = if bold { "font-semibold" } else { "" };
    rsx! {
        text {
            x: "{x}",
            y: "{y}",
            text_anchor: if end { "end" } else { "start" },
            class: "cursor-pointer fill-primary outline-none underline-offset-4 hover:underline focus-visible:underline {weight}",
            font_size: "18",
            role: "button",
            tabindex: "0",
            onclick: move |_| open.set(Some(explain)),
            onkeydown: move |e: Event<KeyboardData>| {
                if e.key() == Key::Enter {
                    open.set(Some(explain));
                }
            },
            "{text}"
        }
    }
}

/// The atomic types feeding vectors, and the structures built from those.
/// Drawn at 760 user units wide and never shown narrower, so its 18px text
/// stays at the app's font floor; a narrow window scrolls it sideways.
#[component]
fn Diagram() -> Element {
    let mut open = use_signal(|| None::<Explainer>);
    // Atomic types along the top; their centres feed the vector.
    let atomic = [
        (40, "Logical"),
        (215, "Integer"),
        (390, "Double"),
        (565, "Character"),
    ];
    rsx! {
        div { class: "mt-4 overflow-x-auto",
            svg {
                xmlns: "http://www.w3.org/2000/svg",
                view_box: "0 0 760 452",
                class: "mx-auto block w-full text-base-content",
                style: "min-width: 760px; max-width: 900px;",
                role: "group",
                "aria-label": "The four atomic types make up a vector. A vector becomes a matrix, then an array; or a factor; or, mixing types, a list, which becomes a data frame.",
                defs {
                    marker {
                        id: "diagram-arrow",
                        "viewBox": "0 0 10 10",
                        "refX": "9",
                        "refY": "5",
                        "markerWidth": "8",
                        "markerHeight": "8",
                        "orient": "auto-start-reverse",
                        path { d: "M0,0 L10,5 L0,10 z", class: "fill-base-content/60" }
                    }
                }

                // The two groups.
                rect {
                    x: "20",
                    y: "8",
                    width: "720",
                    height: "96",
                    rx: "12",
                    class: "fill-none stroke-base-content/30",
                    stroke_dasharray: "6 4",
                }
                DiagramLabel {
                    x: 32,
                    y: 32,
                    text: "Atomic types",
                    explain: ("Atomic types", ATOMIC_INFO),
                    open,
                    bold: true,
                }
                rect {
                    x: "20",
                    y: "124",
                    width: "720",
                    height: "316",
                    rx: "12",
                    class: "fill-none stroke-base-content/30",
                    stroke_dasharray: "6 4",
                }
                DiagramLabel {
                    x: 32,
                    y: 148,
                    text: "Data structures",
                    explain: ("Data structures", STRUCTURES_INFO),
                    open,
                    bold: true,
                }

                for (x , name) in atomic {
                    DiagramBox { key: "{name}", x, y: 46, w: 150, label: name, atomic: true }
                    DiagramArrow { x1: x + 75, y1: 90, x2: 380, y2: 150 }
                }

                DiagramBox { x: 305, y: 150, w: 150, label: "Vector", atomic: false }

                // From the vector.
                DiagramArrow { x1: 380, y1: 194, x2: 125, y2: 255 }
                DiagramLabel { x: 250, y: 215, text: "rows and columns", explain: ("Rows and columns", ROWS_COLUMNS_INFO), open, end: true }
                DiagramArrow { x1: 380, y1: 194, x2: 380, y2: 255 }
                DiagramLabel { x: 390, y: 232, text: "categories", explain: ("Categories", CATEGORIES_INFO), open }
                DiagramArrow { x1: 380, y1: 194, x2: 615, y2: 255 }
                DiagramLabel { x: 510, y: 215, text: "mixed types", explain: ("Mixed types", MIXED_TYPES_INFO), open }

                DiagramBox { x: 40, y: 255, w: 170, label: "Matrix", atomic: false }
                DiagramBox { x: 295, y: 255, w: 170, label: "Factor", atomic: false }
                DiagramBox { x: 530, y: 255, w: 170, label: "List", atomic: false }

                // The second step.
                DiagramArrow { x1: 125, y1: 299, x2: 125, y2: 375 }
                DiagramLabel { x: 135, y: 342, text: "more dimensions", explain: ("Dimensions", DIMENSIONS_INFO), open }
                DiagramArrow { x1: 615, y1: 299, x2: 615, y2: 375 }
                DiagramLabel { x: 605, y: 342, text: "one vector per column", explain: ("One vector per column", PER_COLUMN_INFO), open, end: true }

                DiagramBox { x: 40, y: 375, w: 170, label: "Array", atomic: false }
                DiagramBox { x: 530, y: 375, w: 170, label: "Data frame", atomic: false }
            }
            // Outside the SVG: the explainer is HTML, which an SVG cannot hold.
            if let Some((title, body)) = open() {
                InfoModal { title, body, onclose: move |_| open.set(None) }
            }
        }
    }
}
