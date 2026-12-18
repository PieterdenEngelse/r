//! "Conversion" on every Datatypes tile: a modal on turning other types
//! into this one and this one into others, and what goes wrong. Beginner
//! rules from CLAUDE.md: plain words, explain fully. Below the text, worked
//! examples (code plus what R prints), as in examples.rs: every output is
//! what R really prints; check it in R after changing one.
use crate::components::InfoModal;
use crate::pages::examples::{Example, ExampleList};
use dioxus::prelude::*;

/// Sentences drawn in orange: the conversion trap a beginner falls into.
fn highlight(name: &str) -> &'static [&'static str] {
    match name {
        "Integer" => &["It cuts the decimals off, it does not round: 3.9 becomes 3."],
        "Double" | "Factor" => {
            &["as.numeric() on a factor gives the group numbers, not the values."]
        }
        "Data frame" => &["If the columns mix types, every value becomes text."],
        _ => &[],
    }
}

fn conversion(name: &str) -> Option<&'static str> {
    Some(match name {
        "Logical" => {
            r#"To turn something into TRUE and FALSE, use as.logical().

From numbers: 0 becomes FALSE, and every other number becomes TRUE.

From text: only the words TRUE, true, True and T become TRUE, and FALSE, false, False and F become FALSE. Anything else, such as yes, no or 1, becomes NA. So a column of yes and no does not convert: ask a question about it instead, such as whether each answer is equal to yes, and you get TRUE and FALSE.

The other way round: as.numeric() turns TRUE into 1 and FALSE into 0. That is why sum() on TRUE and FALSE counts the TRUEs, and mean() gives the share that is TRUE. as.character() turns them into the words TRUE and FALSE.

When you put logical values together with numbers in one vector, R turns them into 1 and 0 by itself. Together with text, they become the words TRUE and FALSE."#
        }
        "Integer" => {
            r#"To turn something into a whole number, use as.integer().

From a decimal number: It cuts the decimals off, it does not round: 3.9 becomes 3. If you want the nearest whole number, use round() first.

From text: as.integer() reads text such as 42 fine, but text that is not a plain number, such as forty-two, becomes NA, and R warns you.

From logical: TRUE becomes 1 and FALSE becomes 0.

The other way round: as.numeric() turns an integer into a double, and nothing is lost. R does that by itself whenever a sum needs decimals, so you rarely have to. as.character() turns it into text."#
        }
        "Double" => {
            r#"To turn something into a number, use as.numeric(). It is the conversion you will need most, because numbers often arrive as text from a file.

From text: plain numbers such as 3.5 or 0123 convert fine (the leading zero is dropped). A decimal comma, as in 3,5, does not: it becomes NA. So does anything with a symbol or a word in it, such as a price with a euro sign. R then warns that NAs were introduced. Take that warning seriously: count the NAs and look at the values that failed, then clean them and convert again.

From logical: TRUE becomes 1 and FALSE becomes 0.

From a factor, be careful. as.numeric() on a factor gives the group numbers, not the values. A factor of the values 10, 20, 10 becomes 1, 2, 1. Turn it into text first with as.character(), then into numbers.

The other way round: as.integer() cuts the decimals off, and as.character() turns the number into text."#
        }
        "Character" => {
            r#"To turn anything into text, use as.character(). It always works: numbers, TRUE and FALSE, and the groups of a factor all become their words.

Text into numbers: as.numeric(). This works only for text that is a plain number. Everything else becomes NA, and R warns that NAs were introduced. Check for that warning, because one stray word in a column is enough to make a whole column of numbers arrive as text.

Text into TRUE and FALSE: as.logical(). Only words like TRUE, true and T work; yes and no become NA.

Text into groups: factor() turns a column of repeating words, such as sizes or colours, into a factor.

Keep codes such as postcodes and phone numbers as text. Turned into numbers, they lose their leading zeros, and there is no getting them back.

When you put text together with any other values in one vector, R turns them all into text by itself."#
        }
        "Vector" => {
            r#"All values in a vector have the same type. When you put different types together with c(), R picks the one type that can hold them all, and converts the rest: TRUE and FALSE become 1 and 0 next to numbers, and everything becomes text as soon as one value is text. R does this without warning, so check with class() or str() when a vector looks odd.

To convert a whole vector, use as.numeric(), as.character(), as.logical() or as.integer(). They work on every value at once.

Into other structures: as.list() makes a list with each value in its own part, matrix() lays the values out in rows and columns, factor() turns repeating values into groups, and data.frame() puts several vectors of the same length side by side as columns.

And back: unlist() turns a list into a vector, and taking one column out of a data frame gives you a vector."#
        }
        "List" => {
            r#"A list can hold every type at once, so nothing inside it is converted. Converting happens when you take it apart.

unlist() turns a list into one vector. Because a vector holds one type only, everything is converted to the type that fits all: one piece of text and all the numbers become text too.

as.data.frame() turns a list into a data frame, if every part has the same length: each part becomes a column. In fact a data frame is a list of columns of equal length, so as.list() on a data frame gives you that list of columns back.

To take one part out of a list without converting it, pick it by name with a dollar sign or double square brackets. It comes out exactly as it went in."#
        }
        "Matrix" => {
            r#"as.data.frame() turns a matrix into a data frame. Each column of the matrix becomes a column of the data frame. If the matrix had no column names, R names them V1, V2 and so on.

as.matrix() turns a data frame into a matrix. That is fine for a data frame of numbers only. If the columns mix types, every value becomes text, because a matrix holds one type only.

as.vector() turns a matrix into a plain vector. The values come out column by column: all of the first column, then the second, the same order in which matrix() fills them in.

To change the type of the values, use as.numeric(), as.character() and the like. The grid of rows and columns is lost; put the result back into matrix() if you need it again."#
        }
        "Array" => {
            r#"as.vector() turns an array into a plain vector of all its values. They come out in the order R stores them: down the first column of the first layer, then the next column, and so on through every layer.

Picking one layer out of an array, with square brackets, gives you a matrix.

To turn an array into a table you can analyse, with one row per value and a column for each direction, use as.data.frame() on as.table() of the array. That form is what most R tools and plotting packages prefer.

An array holds one type only, like a matrix. Converting its values with as.numeric() or as.character() loses the layout, so put the result back into array() if you need it."#
        }
        "Factor" => {
            r#"To make a factor, use factor() or as.factor() on text or numbers. Every different value becomes a group. factor() also lets you set the order of the groups, such as small, medium, large.

Back to text: as.character() gives you the words of the groups. This always works.

Back to numbers needs care. as.numeric() on a factor gives the group numbers, not the values. A factor of the values 10, 20, 10 becomes 1, 2, 1, because 10 is the first group and 20 the second. Turn the factor into text first with as.character(), then into numbers with as.numeric().

This trap is common, because a column of numbers sometimes arrives as a factor from older code or a file. If numbers suddenly look like 1, 2, 3, check with class() whether the column is a factor."#
        }
        "Data frame" => {
            r#"To make a data frame, data.frame() puts vectors of the same length side by side as columns, as.data.frame() turns a matrix or a list into one, and read.csv() reads one from a CSV file.

To turn a data frame into a matrix, use as.matrix(). If the columns mix types, every value becomes text. Pick only the number columns first if you want a matrix of numbers.

Most conversions happen to one column at a time. A column often arrives with the wrong type from a file: numbers as text because of a stray word, or groups as plain text. Take the column out, convert it with as.numeric(), factor() and the like, and put it back in the same place.

str() shows every column with its type, so run it right after reading a file to see which columns need converting."#
        }
        _ => return None,
    })
}

fn examples(name: &str) -> &'static [Example] {
    match name {
        "Logical" => &[
            ("Numbers: 0 becomes FALSE, every other number TRUE.", "as.logical(c(0, 1, 5))", "[1] FALSE  TRUE  TRUE"),
            ("Only words like TRUE, true and T convert; yes becomes NA.", "as.logical(c(\"TRUE\", \"true\", \"T\", \"yes\"))", "[1] TRUE TRUE TRUE   NA"),
            ("Turn yes and no into TRUE and FALSE by asking a question.", "answers <- c(\"yes\", \"no\", \"yes\")\nanswers == \"yes\"", "[1]  TRUE FALSE  TRUE"),
            ("TRUE becomes 1 and FALSE becomes 0.", "as.numeric(c(TRUE, FALSE))", "[1] 1 0"),
            ("So sum() counts the TRUEs, and mean() gives the share.", "sum(answers == \"yes\")\nmean(answers == \"yes\")", "[1] 2\n[1] 0.6666667"),
            ("Next to a number, R turns TRUE into 1 by itself.", "c(TRUE, 5)", "[1] 1 5"),
        ],
        "Integer" => &[
            ("as.integer() cuts the decimals off.", "as.integer(3.9)", "[1] 3"),
            ("Round first for the nearest whole number.", "as.integer(round(3.9))", "[1] 4"),
            ("Text that is a plain number converts.", "as.integer(\"42\")", "[1] 42"),
            ("Other text becomes NA, and R warns you.", "as.integer(\"forty-two\")", "[1] NA\nWarning message:\nNAs introduced by coercion "),
            ("Into a double: nothing is lost.", "typeof(as.numeric(5L))", "[1] \"double\""),
            ("Into text.", "as.character(42L)", "[1] \"42\""),
        ],
        "Double" => &[
            ("Text into numbers. The leading zero is dropped.", "as.numeric(c(\"3.5\", \"0123\"))", "[1]   3.5 123.0"),
            ("A decimal comma fails.", "as.numeric(\"3,5\")", "[1] NA\nWarning message:\nNAs introduced by coercion "),
            ("Swap the comma for a point first, with sub().", "as.numeric(sub(\",\", \".\", \"3,5\"))", "[1] 3.5"),
            ("A word or symbol in the text fails too.", "as.numeric(\"12 kg\")", "[1] NA\nWarning message:\nNAs introduced by coercion "),
            ("The factor trap: the group numbers, not the values.", "f <- factor(c(10, 20, 10))\nas.numeric(f)", "[1] 1 2 1"),
            ("Turn the factor into text first.", "as.numeric(as.character(f))", "[1] 10 20 10"),
        ],
        "Character" => &[
            ("Numbers become text.", "as.character(c(1.5, 2, 10))", "[1] \"1.5\" \"2\"   \"10\" "),
            ("So do TRUE and FALSE.", "as.character(TRUE)", "[1] \"TRUE\""),
            ("Text into numbers: one stray word becomes NA, with a warning.", "x <- c(\"1\", \"2\", \"three\")\nas.numeric(x)", "[1]  1  2 NA\nWarning message:\nNAs introduced by coercion "),
            ("A postcode as a number loses its leading zero.", "as.numeric(\"01234\")", "[1] 1234"),
            ("One piece of text turns everything next to it into text.", "c(1, TRUE, \"a\")", "[1] \"1\"    \"TRUE\" \"a\"   "),
            ("Repeating words into groups.", "factor(c(\"small\", \"large\", \"small\"))", "[1] small large small\nLevels: large small"),
        ],
        "Vector" => &[
            ("Numbers and TRUE: TRUE becomes 1.", "c(1, 2.5, TRUE)", "[1] 1.0 2.5 1.0"),
            ("Numbers and text: everything becomes text.", "c(1, \"a\")", "[1] \"1\" \"a\""),
            ("Into a list, each value in its own part.", "as.list(c(1, 2))", "[[1]]\n[1] 1\n\n[[2]]\n[1] 2\n"),
            ("Into rows and columns.", "matrix(1:6, nrow = 2)", "     [,1] [,2] [,3]\n[1,]    1    3    5\n[2,]    2    4    6"),
            ("And a list back into a vector.", "unlist(list(1, 2, 3))", "[1] 1 2 3"),
        ],
        "List" => &[
            ("unlist() makes one vector, so everything becomes text.", "unlist(list(1, \"a\", TRUE))", "[1] \"1\"    \"a\"    \"TRUE\""),
            ("Parts of the same length become the columns of a data frame.", "as.data.frame(list(name = c(\"Ann\", \"Bob\"), age = c(23, 31)))", "  name age\n1  Ann  23\n2  Bob  31"),
            ("A part taken out by name comes out unchanged.", "p <- list(name = \"Ann\", scores = c(7, 9))\np$scores", "[1] 7 9"),
            ("A data frame turned into a list: its columns.", "as.list(data.frame(a = 1:2, b = 3:4))", "$a\n[1] 1 2\n\n$b\n[1] 3 4\n"),
        ],
        "Matrix" => &[
            ("Into a data frame; the columns are named V1, V2.", "m <- matrix(1:4, nrow = 2)\nas.data.frame(m)", "  V1 V2\n1  1  3\n2  2  4"),
            ("Into a vector, column by column.", "as.vector(m)", "[1] 1 2 3 4"),
            ("Converting the values loses the grid.", "as.character(m)", "[1] \"1\" \"2\" \"3\" \"4\""),
            ("A data frame with mixed columns becomes a matrix of text.", "as.matrix(data.frame(a = 1:2, b = c(\"x\", \"y\")))", "     a   b  \n[1,] \"1\" \"x\"\n[2,] \"2\" \"y\""),
        ],
        "Array" => &[
            ("Into a vector of all its values.", "a <- array(1:8, dim = c(2, 2, 2))\nas.vector(a)", "[1] 1 2 3 4 5 6 7 8"),
            ("One layer is a matrix.", "a[, , 1]", "     [,1] [,2]\n[1,]    1    3\n[2,]    2    4"),
            ("Into a table with one row per value; head() shows the first rows.", "head(as.data.frame(as.table(a)), 3)", "  Var1 Var2 Var3 Freq\n1    A    A    A    1\n2    B    A    A    2\n3    A    B    A    3"),
        ],
        "Factor" => &[
            ("Text into groups; R sorts them alphabetically.", "s <- factor(c(\"small\", \"large\", \"small\"))\ns", "[1] small large small\nLevels: large small"),
            ("Set the order yourself with levels.", "factor(c(\"small\", \"large\", \"small\"), levels = c(\"small\", \"large\"))", "[1] small large small\nLevels: small large"),
            ("Back to text always works.", "as.character(s)", "[1] \"small\" \"large\" \"small\""),
            ("The trap: numbers come back as group numbers.", "f <- factor(c(10, 20, 10))\nas.numeric(f)", "[1] 1 2 1"),
            ("Through text, you get the values.", "as.numeric(as.character(f))", "[1] 10 20 10"),
            ("class() tells you it is a factor.", "class(f)", "[1] \"factor\""),
        ],
        "Data frame" => &[
            ("str() shows the age column arrived as text (chr).", "df <- data.frame(name = c(\"Ann\", \"Bob\"), age = c(\"23\", \"31\"))\nstr(df)", "'data.frame':\t2 obs. of  2 variables:\n $ name: chr  \"Ann\" \"Bob\"\n $ age : chr  \"23\" \"31\""),
            ("Convert the column and put it back; now it is a number (num).", "df$age <- as.numeric(df$age)\nstr(df)", "'data.frame':\t2 obs. of  2 variables:\n $ name: chr  \"Ann\" \"Bob\"\n $ age : num  23 31"),
            ("Into a matrix: the columns mix types, so all becomes text.", "as.matrix(df)", "     name  age \n[1,] \"Ann\" \"23\"\n[2,] \"Bob\" \"31\""),
            ("A matrix into a data frame.", "as.data.frame(matrix(1:4, nrow = 2))", "  V1 V2\n1  1  3\n2  2  4"),
        ],
        _ => &[],
    }
}

/// The tile's "Conversion" link and its modal: the text, then examples.
/// Nothing for a datatype without a text.
#[component]
pub fn ConversionLink(name: &'static str) -> Element {
    let mut open = use_signal(|| false);
    let Some(body) = conversion(name) else {
        return rsx! {};
    };
    rsx! {
        button {
            class: "link link-primary self-start text-sm",
            aria_label: "Converting to and from {name}",
            onclick: move |_| open.set(true),
            "Conversion"
        }
        if open() {
            InfoModal {
                title: "{name}: conversion",
                body,
                long: true,
                highlight: highlight(name),
                onclose: move |_| open.set(false),
                h4 { class: "mb-2 mt-2 break-after-avoid text-lg font-semibold", "Examples" }
                ExampleList { list: examples(name) }
            }
        }
    }
}
