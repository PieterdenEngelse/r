//! "When to use" on every Datatypes tile: a modal on when the type is the
//! right choice, when it is not, and what to use instead. Beginner rules
//! from CLAUDE.md: plain words, no code examples, explain fully.
use crate::components::{InfoButton, Term};
use dioxus::prelude::*;

/// Words in a "When to use" text that open their own explanation.
fn terms(name: &str) -> &'static [Term] {
    match name {
        "Matrix" => MATRIX_TERMS,
        "Data frame" => DATA_FRAME_TERMS,
        _ => &[],
    }
}

/// Sentences in a "When to use" text drawn in orange: the rule a beginner
/// most often gets wrong.
fn highlight(name: &str) -> &'static [&'static str] {
    match name {
        "Factor" => &["Only group them into a factor, such as age groups, when you mean to compare the groups."],
        _ => &[],
    }
}

const DATA_FRAME_TERMS: &[Term] = &[Term {
    phrase: "CSV",
    title: "CSV",
    body: r#"CSV stands for comma-separated values. It is a plain text file that holds a table: one row of the table on each line, with a comma between the columns. The first line usually holds the column names.

You can open a CSV file in any text editor and read it yourself, which is what makes it so handy. Every spreadsheet program, such as Excel or LibreOffice, can open one and save one, so it is the most common way to move a table from one program to another.

A CSV file holds only the values: no colours, no formulas, no several sheets. That plainness is exactly why R and almost every other program can read it.

In parts of Europe, where a comma is used for decimals, CSV files often put a semicolon between the columns instead. R has a separate reader for those."#,
}];

const MATRIX_TERMS: &[Term] = &[
    Term {
        phrase: "grid",
        title: "Grid",
        body: r#"A grid is values laid out in rows and columns, like the squares on graph paper or the cells of a spreadsheet. Every value has a place given by two numbers: the row it is in and the column it is in.

A chessboard is a grid of 8 rows and 8 columns: 64 squares, and you name any square by its row and column.

In a matrix every square of the grid holds the same kind of value, usually a number. The rows and columns can have names along the edges, but inside the grid there are only values."#,
    },
    Term {
        phrase: "table of correlations",
        title: "Table of correlations",
        body: r#"A correlation is a number between minus 1 and 1 that says how strongly two measurements go up and down together. Near 1: when one goes up, the other goes up too, like height and weight. Near minus 1: when one goes up, the other goes down. Near 0: no clear link.

A table of correlations lists several measurements along the top and the same ones down the side. Each square holds the correlation between the measurement of its row and the measurement of its column. The squares on the diagonal are always 1, because every measurement goes perfectly with itself.

R's cor() makes such a table from a data frame of numbers. It gives it back as a matrix, because every value in it is a number of the same kind."#,
    },
    Term {
        phrase: "ordinary data",
        title: "Ordinary data",
        body: r#"Ordinary data here means the kind most people collect: a list of people, products, sales or survey answers, with a few facts about each. Picture a spreadsheet with a header row and one line per person.

Such data almost always mixes kinds of values: names are text, ages are numbers, an answer is yes or no. A matrix cannot hold that mix, because all its values must be the same type. A data frame can, because each column has its own type.

So for ordinary data, use a data frame."#,
    },
    Term {
        phrase: "record",
        title: "Record",
        body: r#"A record is everything you know about one thing, kept together: one person, one sale, one answer to a survey. In a table, a record is one row.

Every record has the same facts in the same order: for a person, perhaps a name, an age and a town. Those facts are the columns.

In a data frame every row is a record. That is why the values of one person stay together when you sort or filter the table."#,
    },
];

fn when_to_use(name: &str) -> Option<&'static str> {
    Some(match name {
        "Logical" => {
            r#"Use logical values whenever something is a yes-or-no fact: did the person answer, is the item in stock, did the patient recover. A column of TRUE and FALSE says that more clearly than a column of words such as yes and no, or numbers such as 1 and 0.

You also use them all the time without storing them: every time you pick out data with a question, such as only the people over 18, R works with a row of TRUE and FALSE behind the scenes.

They are the right choice for counting too. Ask a question about every value and add up the answers, and you know how many matched.

Do not use them when there are more than two answers. Yes, no and maybe is three groups: use a factor. And if a yes-or-no fact can be unknown, keep it logical and use NA for the unknown ones, rather than inventing a third word."#
        }
        "Integer" => {
            r#"Honestly: as a beginner you hardly ever need to choose integers yourself. R uses doubles for numbers by default, and they handle whole numbers perfectly well.

Integers show up on their own when you count or number things, for example with a range of whole numbers, and that is fine: R switches between integers and doubles whenever it needs to.

Choose them on purpose only in the rare case where something must be a whole number and you want R to keep it that way, or when a package asks for integers.

Do not use them for anything that can have decimals, such as money, weights or averages: an integer would cut the decimals off. And do not use them for codes that only look like numbers, such as postcodes or phone numbers. Those are text, because you never do sums with them and a leading zero would be lost."#
        }
        "Double" => {
            r#"Use doubles for any number you measure or calculate: prices, heights, weights, temperatures, percentages, averages, results of sums. You do not have to do anything for it: every number you type is a double.

Doubles are the right choice for counts too, in everyday work. A count of 3 stored as a double behaves exactly like one stored as an integer.

Do not use them for things that only look like numbers: postcodes, phone numbers, customer numbers or years used as labels. You never do sums with those, and storing them as numbers can drop leading zeros. Keep them as text.

Do not use them for categories that happen to be coded as numbers either, such as 1 for small, 2 for medium and 3 for large. Turn those into a factor, so R treats them as groups rather than as amounts.

And when you compare two calculated decimals for being exactly equal, remember the tiny rounding differences, and use all.equal() instead."#
        }
        "Character" => {
            r#"Use character for text that is really text: names, addresses, comments, free answers to a question, file names, labels for plots.

Use it also for codes that look like numbers but are not amounts: postcodes, phone numbers, customer numbers, product codes. You never add them up, and text keeps leading zeros.

Do not use plain text for categories that repeat, such as sizes, colours or the answers to a multiple-choice question. Text works, but a factor is better: R then knows they are groups, keeps them in a sensible order, and plots and statistics handle them properly.

And do not leave numbers as text. Data from a file sometimes arrives that way, when a column holds a stray word or a symbol among the numbers. Sums then fail. Clean the column and turn it into numbers with as.numeric()."#
        }
        "Vector" => {
            r#"Use a vector for a row of values of the same kind: the ages of a group of people, the prices of some products, a list of names. It is the simplest structure, and the right one whenever you have one kind of fact about several things.

You are using vectors all the time anyway: a single number is a vector of one, and every column of a data frame is a vector.

Vectors are ideal for quick sums and summaries: the average, the total, the largest value. R works on the whole vector at once.

Do not use a vector when the values are of different kinds, such as a name, an age and a yes-or-no answer about one person: R would turn them all into text. Use a list for that.

And when you have several facts about each of several things, such as the name, age and town of every person, do not keep separate vectors side by side. Put them together in a data frame, so the values of one person stay in one row."#
        }
        "List" => {
            r#"Use a list to keep things together that belong together but do not fit in a table: everything about one person, including a row of test scores; the settings for an analysis; a mix of a number, a text and a small table.

Each part can be a different type and a different length, which no other structure allows.

You will use lists most when you read results. Many R functions give back a list, for example a statistical test, with each result in its own named part. Knowing how to take a part out by name is the main skill you need.

Do not use a list for data in rows and columns, such as the same facts about many people. A data frame does that much better: you can see it as a table, pick rows and columns, and summarise every column.

And do not use a list for a row of values of the same kind. A vector is simpler and lets you do sums on all values at once."#
        }
        "Matrix" => {
            r#"Use a matrix for a grid of numbers where every value means the same kind of thing: distances between cities, scores of several judges on several dancers, the pixels of a grey image. It is the structure for maths on whole tables of numbers.

Some statistical functions expect a matrix, and a few give one back, such as a table of correlations.

When you make a matrix, you say how many rows you want, and R works out the number of columns itself: six values in two rows give three columns.

R fills a matrix down the columns, not across the rows. The first values go down the first column, and when it is full R carries on at the top of the next one. Set byrow to TRUE if you want it filled across the rows instead.

If the values do not divide evenly over the rows, R starts again from the first value to fill the gap, and warns you.

Do not use a matrix for ordinary data with a mix of facts per record, such as names next to ages next to towns. A matrix holds one type only, so R would turn every value into text. That is what a data frame is for.

As a beginner, if you are unsure, choose a data frame. You can always turn a data frame of numbers into a matrix later, when a function needs one."#
        }
        "Array" => {
            r#"Use an array for numbers that really have more than two directions: a measurement for each person, on each day, at each hour; or a colour image, with one layer of pixels for red, one for green and one for blue.

Arrays are common in maths, simulations and image work.

For everyday data analysis you will rarely need one. Data with extra directions can almost always be written as a table instead, with an extra column saying which day or which hour a row belongs to. Many R tools, including the popular plotting packages, prefer that form.

So as a beginner: do not reach for an array. Use a data frame, and come back to arrays when a task or a package really asks for one."#
        }
        "Factor" => {
            r#"Use a factor for any column that holds categories: a fixed set of groups that values fall into. Sizes, colours, countries, the answers to a multiple-choice question, the treatment group in an experiment, yes and no when you want to compare the two groups.

Turn such columns into factors before you plot or analyse them. Plots then draw one bar or box per group, tables count per group, and statistical models compare the groups.

Factors are especially useful when the groups have an order, such as small, medium and large, or low, middle and high. Set the order once, and every plot and table follows it.

Do not use a factor for text where nearly every value is different, such as names, addresses or comments. Those are not groups: keep them as character.

And do not use a factor for real numbers, such as ages or prices, even when there are only a few different values. You want to calculate with those. Only group them into a factor, such as age groups, when you mean to compare the groups."#
        }
        "Data frame" => {
            r#"Use a data frame for almost any data you want to analyse: anything that fits in rows and columns, with one row per record and one column per fact. People with their name, age and town; sales with their date, product and amount; answers to a survey.

It is the structure you will use most in R. Data you read from a CSV or Excel file arrives as a data frame, and most plotting and statistics functions expect one.

It is the right choice as soon as you have more than one fact about each thing, because it keeps the facts of one record together in one row, while each column keeps its own type.

Do not use a data frame for a single row of values of one kind: a vector is simpler. And do not use it for things that do not line up in rows, such as a mix of results of different sizes. Use a list for that.

When in doubt, choose a data frame."#
        }
        _ => return None,
    })
}

/// The tile's "When to use" link and its modal. Nothing for a datatype
/// without a text.
#[component]
pub fn WhenToUseLink(name: &'static str) -> Element {
    let Some(body) = when_to_use(name) else {
        return rsx! {};
    };
    rsx! {
        InfoButton {
            title: "{name}: when to use",
            body,
            label: "When to use",
            terms: terms(name),
            highlight: highlight(name),
        }
    }
}
