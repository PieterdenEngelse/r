//! The info button text for every tile header in the app, looked up by the
//! page (or datatype) the tile is on and the tile's title. RULE: every tile
//! header has an info button, so a new tile gets an entry here.
//!
//! Written for beginners (CLAUDE.md): plain words, no jargon, no code
//! examples (naming a function is fine). The tile says it in one sentence;
//! the modal explains it fully: what it is, why you would use it, how, and
//! the mistakes beginners make. Long texts flow over two columns.

/// The modal text for tile `tile` on `page`, if it has one.
pub fn info(page: &str, tile: &str) -> Option<&'static str> {
    Some(match (page, tile) {
        // ---- Datatypes page ----
        ("Datatypes", "Logical") => {
            r#"A logical value is the answer to a yes-or-no question. It can only be TRUE or FALSE, written in capitals and without quotes.

You get logical values whenever you compare things: is this age over 18, is this name equal to Ann, is this price below 10? R answers each question with TRUE or FALSE.

Their most important use is picking out data. Ask a question about every row of a table, and R keeps the rows where the answer is TRUE. That is how you select, say, only the people over 18.

There is a third value you will meet: NA. It means "not available": R does not know the answer, usually because a value in your data is missing. Any question about a missing value gives NA back, not TRUE or FALSE.

In sums, TRUE counts as 1 and FALSE as 0. That makes it easy to count how many answers were TRUE."#
        }
        ("Datatypes", "Integer") => {
            r#"An integer is a whole number: no decimals, no fractions. Counts are a good example: the number of children in a family, the number of times something happened.

R does not make integers on its own. Every number you type is stored as a double, R's normal number type, even when it has no decimals. You get an integer only when you ask for one, or from a few functions that count, such as a range of whole numbers made with a colon.

For almost everything a beginner does, the difference between an integer and a double does not matter. R moves between the two by itself when it needs to, and the results look the same.

You will mostly notice integers when R reports the type of something, for instance in the overview that str() gives. If it says int, the values are whole numbers stored as integers.

Integers have a limit of about two billion. Doubles go much further, which is one reason R uses doubles by default."#
        }
        ("Datatypes", "Double") => {
            r#"Double is R's normal type for numbers. Every number you type is a double, whether it has decimals or not: a price, a height, a temperature, a count.

The name is short for "double precision". A double keeps about 15 to 16 digits, which is far more than you will ever need for measurements.

Computers store most decimals as very close approximations, not exactly. Very rarely you will see a result that is a tiny bit off, a long way after the decimal point. It is not a mistake in your work. When you compare two decimals for being exactly equal, all.equal() is safer, because it allows for that tiny difference.

A double can also hold three special values: Inf for infinity, minus Inf, and NaN, "not a number", for a sum that has no answer. Missing values are NA, as in every other type.

When R reports types, doubles appear as num or dbl. For all practical purposes, "numeric" means the same."#
        }
        ("Datatypes", "Character") => {
            r#"Character is R's type for text: a name, a word, a whole sentence, a postcode. Each piece of text sits between quotes, double or single.

One character value can hold a whole sentence; it does not mean a single letter. A vector of names holds one name per value.

The quotes matter. With quotes, R reads text. Without them, R thinks you mean a name you stored something under, and complains if there is none. That is one of the most common beginner errors.

A number in quotes is text, not a number, and R will not do sums with it. Data read from a file sometimes arrives this way, for example when a column holds a stray word among the numbers. as.numeric() turns text that looks like numbers back into numbers.

R has many functions for text: paste() joins pieces together, nchar() counts characters, toupper() and tolower() change capitals, and substr() cuts out part of a text."#
        }
        ("Datatypes", "Vector") => {
            r#"The vector is R's most basic structure. It is a row of values, all of the same type: all numbers, all text, or all TRUE or FALSE. Everything else in R is built from vectors.

Even a single value is a vector: a vector of length one. That is why R handles one number and a thousand numbers the same way.

You make a vector with c(), short for combine, and usually store it under a name with the arrow, so you can use it later. length() tells you how many values it holds.

The strength of vectors is that R works on all values at once. Add a number to a vector and it is added to every value; give a vector to mean() and you get the average of all of them. You rarely need to go through values one by one.

Because a vector holds one type only, mixing types changes them. Put a number and a word together and R turns the number into text, so both are text."#
        }
        ("Datatypes", "List") => {
            r#"A list is a container that can hold anything: numbers, text, TRUE or FALSE, whole vectors, tables, even other lists. Unlike a vector, each part can be a different type and a different length.

Think of it as a bag with labelled pockets. One pocket might hold a name, the next a row of test scores, the next a whole table.

You make one with list(), and usually give each part a name. The dollar sign then takes a part out by that name. Two pairs of square brackets take a part out by position.

You will meet lists more often than you make them. Many R functions return their results as a list: a statistical test, for example, gives back a list holding the test value, the p-value and more, each in its own named part.

A data frame is a special kind of list: one where every part is a column and all columns have the same length."#
        }
        ("Datatypes", "Matrix") => {
            r#"A matrix is a grid of values in rows and columns, like a table, but with one rule: every value has the same type. In practice that is almost always numbers.

You make one with matrix(), which takes a row of values and folds it into the number of rows you ask for. R fills the grid column by column, top to bottom.

To pick a value, give its row and its column in square brackets, in that order. Give only a row to get the whole row, or only a column to get the whole column.

Matrices are used for maths on tables of numbers, and some statistical functions expect one. dim() gives the number of rows and columns.

For data that mixes text and numbers, such as names next to ages, a matrix is the wrong choice: it would turn everything into text. Use a data frame instead."#
        }
        ("Datatypes", "Array") => {
            r#"An array is a matrix with more than two directions. A matrix has rows and columns; an array can add layers on top, like a stack of tables of the same size.

All its values have the same type, just like a matrix and a vector.

You make one with array(), giving the values and the size in each direction. To pick a value you give one position per direction: row, column, then layer.

Arrays are for data that really has more than two directions, such as a measurement for each person, on each day, at each hour.

As a beginner you will rarely need one. Most data fits in rows and columns, and a data frame is the better tool for it."#
        }
        ("Datatypes", "Factor") => {
            r#"A factor is R's type for categories: data where each value is one of a fixed set of groups. Sizes such as small, medium and large; answers such as yes and no; days of the week.

The groups are called levels. A factor knows all its levels, even ones that do not appear in the data, and it keeps them in an order.

Why not just use text? Because R treats a factor as groups. Plots draw one bar or box per group, tables count per group, and statistical models compare the groups.

The order matters. By default R puts levels in alphabetical order, which is often wrong: large before medium before small. You can give your own order when you make the factor, and plots and tables follow it.

Behind the scenes R stores each value as a number pointing at its group, but it always shows you the names. table() counts how many values fall in each group."#
        }
        ("Datatypes", "Data frame") => {
            r#"A data frame is R's table, and the structure you will use most. It looks like a spreadsheet: each row is one record, such as a person, and each column is one fact about it, such as their name, age or town.

Each column is a vector, so all values in one column have the same type. Different columns can have different types: names as text next to ages as numbers.

All columns have the same length, so every row is complete. A missing value is shown as NA.

You usually get a data frame by reading a file: read.csv() for a CSV file, and packages such as readxl for Excel files. You can also make one yourself with data.frame().

To get to know one, head() shows the first rows, summary() sums up each column, and str() lists the columns with their types. The dollar sign picks a column by its name, and in RStudio clicking the table in the Environment pane opens it as a spreadsheet."#
        }

        // ---- Datatype sub-pages ----
        ("Logical", "Comparing") => {
            r#"A comparison asks R a question about two values, and R answers TRUE or FALSE.

There are six of them: equal to (two equals signs), not equal to (an exclamation mark and an equals sign), smaller than, bigger than, smaller than or equal to, and bigger than or equal to.

The double equals sign is the one beginners trip over. A single equals sign does something different: it gives a value a name, like the arrow. To ask whether two things are equal, always write two.

Comparisons work on whole vectors at once. Compare a vector of ages with 18 and you get one TRUE or FALSE per age.

Text can be compared too: equal and not equal work as you would expect, and smaller and bigger follow alphabetical order. A comparison with a missing value gives NA, because R cannot know the answer."#
        }
        ("Logical", "Combining") => {
            r#"Often one question is not enough: you want people who are over 18 and live in Amsterdam. These three symbols combine answers.

The ampersand, &, means "and": the result is TRUE only when both answers are TRUE.

The vertical bar, |, means "or": the result is TRUE when at least one of the answers is TRUE, and FALSE only when both are FALSE.

The exclamation mark, !, means "not": it turns TRUE into FALSE and FALSE into TRUE. Put it in front of a question to ask the opposite.

Like comparisons, these work value by value along a whole vector. Use round brackets to group questions when you mix "and" and "or", so it is clear which belongs to which."#
        }
        ("Logical", "Counting") => {
            r#"When you do sums with logical values, R counts TRUE as 1 and FALSE as 0.

That gives a simple way to count. Ask a question about every value in a vector, and sum() of the answers tells you how many were TRUE: how many people are over 18, how many prices are above 100.

mean() of the answers gives the share that was TRUE, as a number between 0 and 1. Multiply by 100 for a percentage.

If any answer is NA, because a value was missing, the sum and the mean are NA as well. Tell the function to skip missing values, with its na.rm setting, to get a number anyway.

which() goes one step further: it tells you the positions of the TRUE answers, so you know which values matched."#
        }
        ("Integer", "Writing one") => {
            r#"Every number you type is stored as a double, even a whole number without decimals. To ask R for an integer instead, put a capital L directly after the number.

The L is a leftover from older computer languages, where it stood for "long integer". It is not a letter of the alphabet here, just a marker.

You rarely need to do this. R switches between integers and doubles by itself, and results look the same either way.

You will see integers come from R itself more often than you write them: counting functions and ranges of whole numbers give integers.

is.integer() tells you whether a value is stored as an integer. If you want to know whether a number is whole, regardless of how it is stored, compare it with its rounded value instead."#
        }
        ("Integer", "Sequences") => {
            r#"A colon between two numbers gives every whole number from the first to the second, counting one at a time. It is the quickest way to make a row of numbers.

It counts down too, when the first number is bigger than the second.

Sequences are handy for numbering things, for picking the first few values of a vector, or for making example data.

For any other step size, use seq(): you tell it where to start, where to stop, and how big each step is, or how many values you want in total.

rep() is the related function for repeating: it repeats a value, or a whole vector, as many times as you ask."#
        }
        ("Integer", "Converting") => {
            r#"as.integer() turns a value into a whole number. With a decimal number, it simply cuts off everything after the decimal point. It does not round: a number just below 4 becomes 3.

For negative numbers it also cuts towards zero, so a number just below minus 3 becomes minus 3.

To round to the nearest whole number instead, use round(). ceiling() always rounds up, and floor() always rounds down.

as.integer() also turns text that looks like a whole number into a number. Text that does not look like a number becomes NA, and R warns you about it.

The same idea runs through R: as.numeric() makes a double, as.character() makes text, and as.logical() makes TRUE or FALSE."#
        }
        ("Double", "Decimals") => {
            r#"R writes decimals with a point, the way English does. A comma never means a decimal in R: it separates values.

This catches out many people whose language uses a decimal comma. Type a number with a comma and R sees two separate numbers, or gives an error.

The same matters when you read data. A file saved with decimal commas, common in Dutch, German or French spreadsheets, needs read.csv2() instead of read.csv(), or the numbers arrive as text.

Very large and very small numbers can be written in a short form: a number, the letter e, and a power of ten. R prints very large or small results that way too.

R shows about seven digits by default, but it keeps many more behind the scenes. round() changes the number itself; the printed form is only a display."#
        }
        ("Double", "Rounding") => {
            r#"round() rounds a number to as many decimals as you ask. Without a number of decimals, it rounds to a whole number.

When a number is exactly halfway, R rounds to the nearest even number. That surprises people used to always rounding up, but over many numbers it avoids a bias upwards.

ceiling() always rounds up to the next whole number, and floor() always rounds down. trunc() just cuts off the decimals.

signif() rounds to a number of significant digits instead of decimals, useful for very large or very small numbers.

All of these work on a whole vector at once. Round only for showing results: keep the full numbers for your calculations, so small errors do not add up."#
        }
        ("Double", "Special values") => {
            r#"A double can hold a few values that are not ordinary numbers.

Inf means infinity: a number bigger than any other. You get it by dividing a positive number by zero. Dividing a negative number by zero gives minus infinity.

NaN means "not a number". It is the result of a sum that has no sensible answer, such as zero divided by zero.

NA means a value is missing: not available. It is the one you will meet most, as an empty cell in a spreadsheet or a question nobody answered. Any sum with an NA in it gives NA.

is.na() finds missing values, and many functions, such as sum() and mean(), can skip them with their na.rm setting. is.infinite() and is.nan() find the other two."#
        }
        ("Character", "Quotes") => {
            r#"Quotes tell R where a piece of text starts and ends. Everything between them is text, exactly as written, including spaces.

Double quotes and single quotes mean the same thing. Most R code uses double quotes; pick one style and keep to it.

Without quotes, R does not read text: it looks for something you stored under that name. Forgetting the quotes is a very common error, and R answers that the object is not found.

To put a quote inside a piece of text, surround the text with the other kind of quote. Or put a backslash in front of the inner quote, which tells R it is part of the text.

The backslash starts a few other special codes too, such as one for a new line. To write a backslash itself, for example in a Windows file path, write two."#
        }
        ("Character", "Joining") => {
            r#"paste() glues pieces of text together into one, putting a space between the pieces.

paste0() does the same without the space. Use it when the pieces must touch, such as a word and a number in a file name.

You can choose another separator, such as a comma or a dash, with paste()'s sep setting.

Numbers you give it are turned into text along the way, so you can mix words and results in one sentence, such as a label for a plot.

Given vectors, paste() works value by value and gives back one joined text per position. To join all values of one vector into a single text, use its collapse setting."#
        }
        ("Character", "Length") => {
            r#"nchar() counts the characters in a piece of text. Spaces and punctuation count too.

length() is easy to confuse with it but does something else: it counts how many values a vector holds. A vector of three long names has a length of three, whatever the names are.

So nchar() looks inside each text, and length() counts the texts.

Given a vector, nchar() gives back one count per text.

Related functions: substr() cuts out part of a text by position, toupper() and tolower() change capitals, and trimws() removes spaces at the start and end."#
        }
        ("Vector", "Making one") => {
            r#"c() is short for combine. Give it values separated by commas and it returns them as one vector.

You usually store the result under a name with the arrow, the less-than sign followed by a dash. From then on that name holds all the values, and you can use it anywhere.

All values in a vector must be the same type. If you mix them, R changes them to the type that can hold everything: numbers and text together become all text.

c() also joins vectors: give it two vectors and you get one longer vector with all their values in order.

Other ways to make vectors: a colon for a row of whole numbers, seq() for other steps, and rep() for repeated values. length() tells you how many values a vector holds."#
        }
        ("Vector", "Picking values") => {
            r#"Square brackets after a vector's name pick values out of it by their position. R starts counting at 1, so position 1 is the first value. Some other languages start at 0.

You can pick several values at once by putting a vector of positions in the brackets, such as a range made with a colon.

A minus sign in front of a position leaves that value out and keeps all the others.

You can also pick with a question: put a comparison in the brackets, and R keeps the values where the answer is TRUE. That is how you keep only the ages over 18.

Asking for a position past the end gives NA. To change a value, pick it with brackets and give it a new value with the arrow."#
        }
        ("Vector", "Maths on every value") => {
            r#"R does a sum for every value in a vector at once. Multiply a vector by 2 and every value doubles; add 1 and every value goes up by one. There is no need to go through the values one by one.

The same holds for comparisons, and for many functions such as round() and sqrt(): they work on each value and give back a vector of the same length.

Two vectors of the same length are combined position by position: the first with the first, the second with the second, and so on.

If one vector is shorter, R reuses its values from the start until the longer one is done. With a single number that is exactly what you want. With two vectors of unequal length it is usually a mistake, and R warns when the lengths do not fit.

Functions such as sum(), mean(), min() and max() do the opposite: they take a whole vector and give back one number."#
        }
        ("List", "Making one") => {
            r#"list() puts things together that may be of different types and lengths: a name, a row of scores, TRUE or FALSE, even a whole table or another list.

Give each part a name as you make it. Names make the parts easy to get back later and make the list readable when you print it.

A list is the natural way to keep things together that belong together but do not fit in a table, such as everything you know about one person, or all the settings for an analysis.

str() shows a list's structure: the name, type and size of every part, one per line, and the parts of lists inside it, indented.

length() tells you how many parts a list has, and names() lists their names."#
        }
        ("List", "Taking a value out") => {
            r#"The dollar sign takes a part out of a list by its name: the list's name, a dollar sign, and the part's name.

In RStudio, typing a list's name and a dollar sign opens a menu of the names inside it, so you do not have to remember them.

You can also take a part out by name in two pairs of square brackets, with the name in quotes. That form also works when the name is stored in another value.

If you ask for a name that does not exist, you get NULL, R's word for nothing.

To change a part, take it out the same way and give it a new value with the arrow. Giving a new name a value adds a new part to the list."#
        }
        ("List", "One or two brackets") => {
            r#"Lists have two kinds of brackets, and the difference trips up almost everyone.

Think of a list as a train of carriages. One pair of square brackets gives you a shorter train: still a list, holding just the carriages you asked for. Two pairs give you what is inside one carriage: the value itself.

So with one pair you can take several parts at once, but you get a list back. With two pairs you get one part, as its own type: a number, a text, a table.

When you want to calculate with a value, you almost always want two pairs, or the dollar sign. A sum on a one-pair result fails, because R cannot do sums with a list.

When something unexpectedly comes back as a list, the brackets are usually why. class() tells you what you have."#
        }
        ("Matrix", "Making one") => {
            r#"matrix() takes a row of values and folds it into a grid. You say how many rows you want; R works out the number of columns from the number of values.

By default R fills the grid column by column: down the first column, then down the second. Its byrow setting fills it row by row instead.

All values in a matrix have the same type, usually numbers.

You can give the rows and columns names, which makes the matrix easier to read when printed.

cbind() and rbind() build a matrix by putting vectors side by side as columns, or on top of each other as rows."#
        }
        ("Matrix", "Picking values") => {
            r#"To pick a value from a matrix, put two positions in square brackets, separated by a comma: the row first, then the column.

Leave one of them empty to get everything in that direction. Only a row gives the whole row; only a column gives the whole column.

You can pick several rows or columns at once with a vector of positions, and leave some out with a minus sign, just as with vectors.

If the rows or columns have names, you can use the names instead of positions, in quotes.

A single row or column comes back as a plain vector, not a one-row matrix. That is usually what you want."#
        }
        ("Matrix", "Size") => {
            r#"dim() gives the size of a matrix as two numbers: the number of rows, then the number of columns.

nrow() and ncol() give the two numbers one at a time.

length() gives the total number of values, which is rows times columns.

These work on data frames too, where they tell you how many records and how many columns your data has. That is often the first thing to check after loading a file.

t() turns a matrix on its side: rows become columns and columns become rows."#
        }
        ("Array", "Making one") => {
            r#"array() lays values out in more than two directions. You give it the values and the size in each direction: the number of rows, columns and layers.

Picture a stack of small tables, all the same size. Each table is a layer.

R fills the first column of the first layer, then the next column, and starts the next layer when the first one is full.

All values in an array have the same type, as in a vector and a matrix.

dim() gives the size in each direction. A matrix is simply an array with two directions."#
        }
        ("Array", "Picking values") => {
            r#"An array takes one position for each direction in square brackets, separated by commas: row, column, then layer.

Leave a position empty to get everything in that direction. Leaving the row and column empty and giving only a layer gives that whole layer, as a matrix.

As with vectors and matrices, you can pick several positions at once, or leave some out with a minus sign.

Getting the order of the positions right is the hard part. Write it down, or give the directions names, so you know which is which.

apply() runs a function, such as mean(), along one direction of an array, for example to get the average of every layer."#
        }
        ("Array", "When you need one") => {
            r#"Arrays suit data that really has more than two directions: a measurement for each person, on each day, at each hour, or each pixel of a colour image, with one layer per colour.

They are common in maths and image work, but rare in everyday data analysis.

Most data a beginner works with fits in rows and columns: one row per record, one column per fact. A data frame handles that best, because its columns can have different types.

Data with extra directions can usually be written as a table too, with an extra column saying which day or which hour a row belongs to. Many R tools prefer that form.

So learn data frames first, and come back to arrays when your data needs them."#
        }
        ("Factor", "Making one") => {
            r#"factor() turns a vector, usually of text, into categories. Each different value becomes a group, and R remembers the full set of groups.

Use a factor for data that can only take a few fixed values: sizes, colours, answers to a survey question, the treatment group in an experiment.

Once your data is a factor, R treats it as groups. Plots draw one bar or box per group, summary() counts per group, and statistical models compare the groups.

Data read from a file usually arrives as plain text. Turn the columns that hold categories into factors before you plot or analyse them.

A factor cannot quietly take on a new value. Giving it a value that is not one of its groups gives NA and a warning, which protects against typing errors."#
        }
        ("Factor", "Levels") => {
            r#"The levels of a factor are its groups: the values it allows. levels() lists them.

By default R puts the levels in alphabetical order. For names that is fine, but for groups with a natural order it is wrong: large would come before medium and small.

Give your own order with factor()'s levels setting when you make the factor. Plots, tables and summaries then follow that order.

The levels setting also lets you include groups that do not appear in your data yet, so they still show up, with a count of zero.

A factor can be marked as ordered, so R knows that small is less than medium, which is less than large. Then comparisons such as smaller than work on it."#
        }
        ("Factor", "Counting") => {
            r#"table() lists every group with the number of times it occurs in your data. It is the quickest way to see what a column holds.

For a factor, table() shows every level, even those with a count of zero, in the factor's own order.

It works on plain text and numbers too, so it is useful on any column, not only factors.

Give table() two columns and you get a cross table: the count for every combination, such as size by colour.

To turn counts into shares, give the table to prop.table(). summary() on a factor gives the same counts as table()."#
        }
        ("Data frame", "Making one") => {
            r#"data.frame() makes a table from columns. Give each column a name and a vector of values, separated by commas.

All columns must have the same number of values, because every row needs a value in every column. Use NA where a value is missing.

Each column can have its own type: names as text, ages as numbers, a TRUE or FALSE for whether someone answered.

Most of the time you will not make a data frame by hand but read one from a file. Making a small one yourself is useful for practice and for trying things out.

You can add a column later by giving a new column name a value with the dollar sign and the arrow."#
        }
        ("Data frame", "One column") => {
            r#"The dollar sign picks a column out of a data frame by its name: the table's name, a dollar sign, and the column's name. In RStudio a menu of the column names appears as you type.

A column is a vector, so everything that works on vectors works on it: mean() for the average, table() for counts, sum() for a total.

You can also pick columns with square brackets: a row position, a comma, and a column name or position. Leaving the row empty gives all rows.

Several columns at once, picked with square brackets, come back as a smaller data frame.

names() lists the column names. Spaces and odd characters in names make them awkward to use, which is why tidy column names use only letters, numbers and underscores."#
        }
        ("Data frame", "A first look") => {
            r#"After loading data, look at it before you do anything else.

head() shows the first six rows, so you see what the data looks like without printing all of it. tail() shows the last six.

str() lists every column with its type and first few values. It quickly shows when something went wrong in loading, such as numbers that arrived as text.

summary() sums up each column: the smallest, largest, middle and average value for numbers, counts for factors, and the number of missing values.

dim() gives the number of rows and columns. In RStudio, clicking the table in the Environment pane opens it as a spreadsheet you can scroll and sort."#
        }
        ("Data frame", "From a file") => {
            r#"CSV stands for comma-separated values: a plain text file with one row per line and commas between the columns. Every spreadsheet program can save one. read.csv() turns such a file into a data frame.

Store the result under a name with the arrow, or it is printed once and gone.

R looks for the file in its working folder. getwd() shows which folder that is, and in RStudio you can change it in the Session menu. Or give the full path to the file.

A file with decimal commas and semicolons between columns, common in Europe, needs read.csv2() instead.

For Excel files, install the readxl package and use its read_excel(). Always check the result with head() and str() afterwards."#
        }

        // ---- Rstudio page ----
        ("Rstudio", "Source") => {
            r#"The Source pane is a text editor for your R scripts: files ending in .R that hold your code. It opens when you create or open a script, from the File menu.

Code in a script does not run on its own. You send it to the Console, a line or a selection at a time, or the whole script at once.

Write your analysis in a script rather than straight in the Console. A script is saved, so you can run the same steps again tomorrow, fix a mistake halfway, or share it with someone else.

Lines starting with a hash sign are comments: R skips them. Use them to explain what your code does, for others and for yourself later.

RStudio helps as you type: it colours your code, closes brackets, and suggests names of functions and data. Save often with Ctrl+S; an unsaved script's name turns red."#
        }
        ("Rstudio", "Console") => {
            r#"The Console is where R itself runs. Type a command after the greater-than sign and press Enter: R runs it and shows the answer right below.

Code from your script also runs here when you send it, so the Console shows everything that ran, with its results, warnings and errors.

A plus sign instead of the greater-than sign means R is waiting for you to finish the command, usually because a bracket or quote was not closed. Finish it, or press Escape to start over.

The up arrow brings back earlier commands, so you can run or change them again.

What you type in the Console is not saved. Use it to try things out, and keep anything you want to reuse in a script."#
        }
        ("Rstudio", "Environment") => {
            r#"The Environment tab lists everything you have created and stored under a name in this session: values, vectors, tables, functions.

For each one it shows a short preview: a number, the first values of a vector, or the number of rows and columns of a data frame.

Click a data frame to open it as a spreadsheet in the Source pane, where you can scroll, sort and filter it. Click the arrow next to it to see its columns.

The broom icon clears everything from the Environment, which is a good way to check that your script still works from a clean start.

The History tab next to it keeps every command you ran, in order. You can send a command from it back to the Console or into your script."#
        }
        ("Rstudio", "Output") => {
            r#"The bottom right pane holds several tabs.

Files shows the folders on your computer, starting in the working folder, where R reads and saves files by default.

Plots shows the charts you make. The arrows step back through earlier plots, Zoom opens a bigger window, and Export saves a plot as an image or a PDF.

Packages lists the add-ons installed on your computer; ticking one loads it. Install new ones with the Install button.

Help shows R's manual pages. Type a question mark and a function's name in the Console to open its page: what it does, its settings, and examples at the bottom. Viewer shows web content, such as interactive charts."#
        }
        ("Rstudio", "Run the current line") => {
            r#"This sends the line your cursor is on from the script to the Console and runs it. The cursor then moves to the next line, so pressing it again and again steps through your script.

When a command runs over several lines, RStudio sends the whole command, not just the one line.

Select several lines first to run exactly that selection.

This is the way most people work: write a line, run it, look at the result, then write the next.

The Run button at the top of the Source pane does the same."#
        }
        ("Rstudio", "Run the whole script") => {
            r#"This runs every line of the script, from top to bottom, as if you typed them all into the Console in order.

Use it to check that your script works from start to finish. Running lines one at a time, out of order, can hide mistakes that only show when the script runs in one go.

Best done after clearing the Environment, so the script cannot lean on something you made by hand earlier.

If a line gives an error, R stops there and the lines after it do not run.

The Source button at the top of the Source pane does the same."#
        }
        ("Rstudio", "Type <-") => {
            r#"The arrow, a less-than sign followed by a dash, gives a value a name. The value goes on the right, the name on the left. Read it out loud as "gets": the name gets the value.

Once stored, you can use the name anywhere instead of the value, and it appears in the Environment pane.

Giving a name a new value replaces the old one without asking.

Names may contain letters, numbers, dots and underscores, must start with a letter, and are case-sensitive: a name with a capital is a different name.

A single equals sign also works for naming, but the arrow is the usual style in R. The shortcut types it with a space on each side."#
        }
        ("Rstudio", "Clear the console") => {
            r#"This wipes all the text in the Console, so you start with a clean screen.

It only clears what you see. Everything you stored stays in the Environment, and your earlier commands stay in History and come back with the up arrow.

Useful when the Console is full of old output and you want to see clearly what the next command prints.

To really start from nothing, clear the Environment with its broom icon, or restart R from the Session menu.

On a Mac this shortcut uses Ctrl, not Cmd."#
        }
        // ---- Functions page ----
        ("Functions", "str()") => {
            r#"str() gives a short overview of anything: what kind of thing it is, how many values it holds, and the first few of them. The name is short for structure.

It is most useful on a data frame. You get one line per column, with the column's name, its type and its first values. Types are shortened: num for numbers, int for whole numbers, chr for text, logi for TRUE and FALSE, and Factor for groups.

Run it right after you read data from a file. It shows at once whether every column arrived with the type you expect. A column of numbers that shows chr has a stray word or symbol in it somewhere, and needs cleaning before you can calculate with it.

str() never changes anything; it only looks. You can use it as often as you like, on anything, whenever you are not sure what you are working with."#
        }
        ("Functions", "summary()") => {
            r#"summary() describes your values in a few numbers. For numbers it gives the smallest, the largest, the average (Mean) and the middle value (Median), plus the two quartiles: the values a quarter and three quarters of the way up when you sort them.

On a data frame it does this for every column at once, which makes it a quick first check of new data. A Max that is far too large, or an age below zero, often points to a typing mistake in the data.

Missing values are counted separately, as NA's, so you also see how many are missing per column.

What summary() shows depends on the kind of thing you give it. For a factor it counts how many values fall in each group, and for text it only tells you how many values there are. That is why turning a column of repeated words into a factor makes its summary more useful."#
        }
        ("Functions", "head()") => {
            r#"head() shows the first few values of something: the first six, unless you ask for another number. On a data frame it shows the first six rows, with all their columns.

Use it to peek at data that is too long to print. Printing a table of ten thousand rows fills the Console and tells you little; head() shows enough to see what the columns look like.

Its partner tail() shows the last few instead. That is handy for checking that a file was read to the end, or for seeing the newest rows when the data is sorted by date.

Like str(), head() only looks: your data stays as it was. To see the whole table in a spreadsheet-like window in RStudio, use View() instead, with a capital V."#
        }
        ("Functions", "length()") => {
            r#"length() counts how many values something holds. For a vector it is the number of values in it.

A common surprise: length() of a piece of text is 1, not the number of letters. The text is one value. To count the letters, use nchar().

On a data frame, length() gives the number of columns, because a data frame is a set of columns kept together. For the number of rows, use nrow(); for both at once, use dim().

length() is useful for checking your work: did reading the file give the number of values you expected, did picking out the people over 18 leave as many as you thought?"#
        }
        ("Functions", "sum()") => {
            r#"sum() adds up all the values you give it and returns one number.

If even one value is missing (NA), the answer is NA too. That is R being careful: it cannot know the total when a value is unknown. Set the argument na.rm to TRUE to leave the missing values out. na.rm means "NA remove". Many functions have this argument, mean() and max() among them.

sum() is also the way to count. Ask a question about every value, such as which ages are 18 or over, and you get TRUE and FALSE. TRUE counts as 1 and FALSE as 0, so sum() of the answers is the number of TRUEs.

sum() needs numbers. Numbers stored as text give an error: turn them into numbers first with as.numeric()."#
        }
        ("Functions", "mean()") => {
            r#"mean() gives the average: all the values added up and divided by how many there are.

Like sum(), it gives NA when any value is missing. Set na.rm to TRUE to leave the missing values out.

The average can be misleading when a few values are very large or very small. The average of 2, 4 and 90 is 32, which is like none of the three. median() gives the middle value of the sorted values instead, 4 here, and is not pulled along by the odd one out. For incomes, house prices and waiting times, the median often tells you more.

mean() of TRUE and FALSE answers gives the share that is TRUE: 0.75 means three quarters."#
        }
        ("Functions", "round()") => {
            r#"round() rounds a number. Without more, it rounds to a whole number. Give it a second number to keep that many decimals: two decimals for money, for example.

One surprise: a number exactly halfway, such as 2.5, is rounded to the even neighbour. So 2.5 becomes 2, while 3.5 becomes 4. This is an international standard, used so that rounding many halves does not push a total up. You will rarely notice it in real data.

round() changes the value itself, not just how it looks. Round at the end, when you show a result, not in the middle of a calculation: rounding early adds small errors that can grow.

Two relatives always go one way: ceiling() goes up to the next whole number, floor() down."#
        }
        ("Functions", "max()") => {
            r#"max() gives the largest value, and its partner min() the smallest. range() gives both at once.

Like sum() and mean(), they give NA when a value is missing, unless you set na.rm to TRUE.

They work on text too, using alphabetical order: the max of apple and banana is banana. Numbers stored as text are compared that way as well, letter by letter, so 9 counts as larger than 10. That is one more reason to turn such columns into numbers first.

To know where the largest value is rather than what it is, use which.max(): it gives its position, so you can find the row it belongs to."#
        }
        ("Functions", "paste()") => {
            r#"paste() joins pieces of text into one, with a space between them. Numbers are turned into text along the way, so you can mix them freely.

The sep argument sets what goes between the pieces: a dash, a comma, or nothing at all. paste0() is the same function with nothing in between, handy for building file names.

Give it a vector and it joins piece by piece, so you get one result per value: the same greeting for every name in a list, or a whole series of numbered file names at once.

paste() is how you build labels for plots, messages, and names for files and columns from parts you already have."#
        }
        ("Functions", "nchar()") => {
            r#"nchar() counts the characters in a piece of text: letters, digits, spaces and punctuation all count.

Do not confuse it with length(). length() of a text is 1, because it is one value; nchar() is the number of characters inside it.

Give it a vector of texts and you get one count per text. That is useful for checking data: postcodes or product codes that should all be the same length, or answers that are suspiciously short.

A number given to nchar() is turned into text first, so it counts the digits."#
        }
        ("Functions", "toupper()") => {
            r#"toupper() turns text into capitals, and tolower() into small letters. Digits and punctuation stay as they are.

Their main use is making text comparable. To R, Yes, yes and YES are three different words. Turn a column of answers to small letters first, and they all become the same answer, so counting and grouping work as you would expect.

They work on a whole vector at once: every text in it is changed."#
        }
        ("Functions", "c()") => {
            r#"c() puts values together into a vector. The c stands for combine. It is the function you will type most often in R.

Put the values between the brackets, separated by commas. You can combine vectors too: c() of an existing vector and a new value gives a longer vector with the value added at the end.

All values in a vector have the same type. If you combine numbers and text, R turns everything into text, without warning. Check with class() when a result looks odd.

c() with nothing inside gives NULL, R's word for nothing at all. That is useful as an empty start that you add values to later."#
        }
        ("Functions", "seq()") => {
            r#"seq() makes a row of numbers that go up in equal steps. You give the first number, the last number, and either the step size (by) or how many numbers you want (length.out).

Steps can be decimals, such as quarter steps from 0 to 1. For whole numbers going up by one, the colon is a shortcut: 1 colon 5 gives 1 to 5.

You use it to make values for the axis of a plot, to number things, or to try a calculation on a range of values.

seq() stops at or before the last number: if the steps do not land on it exactly, it is left out."#
        }
        ("Functions", "rep()") => {
            r#"rep() repeats values. Give it a value and a number, and you get that value that many times.

Give it a vector, and there are two ways to repeat: times repeats the whole vector, one copy after another; each repeats every value before moving on to the next.

You use it to make test data, labels for groups (the word control ten times, then treatment ten times), or columns that must line up with others.

It works for every type: numbers, text, and TRUE and FALSE."#
        }
        // ---- Rules page ----
        ("Rules", "The .R file") => {
            r#"A script is an ordinary text file, the same kind you could open in Notepad or any text editor. Its name ends in .R, such as analysis.R, so that RStudio and other programs know it holds R code.

In RStudio you make one with File, New File, R Script. It opens in the top-left pane, above the Console. Save it with Ctrl+S; the tab title turns red while there are unsaved changes.

The file holds only code and comments, no results. The results appear in the Console, the Plots pane and the Environment pane each time you run it. That is the point: the script is the recipe, and you can cook it again whenever you like.

A common beginner mistake is to work only in the Console and lose everything at the end of the day. Type your code in a script and run it from there, even while you are only trying things out."#
        }
        ("Rules", "Top to bottom") => {
            r#"R reads a script the way you read a page: the first line first, then the next, down to the end. Each line can use what the lines above it made, but not what comes below.

So order matters. A name must be given a value before a line uses it, and a package must be loaded before you call its functions. If line 10 uses a table that line 20 reads from a file, R stops at line 10 with an error saying the object is not found.

This is also why a script can work for you and fail for someone else. While you work, you run lines in any order, and the Environment remembers everything. Someone who runs the file from the top gets only what the file itself makes.

Check a script now and then by restarting R and running the whole file from the top. If it runs to the end without errors, it will work for others too."#
        }
        ("Rules", "Running it") => {
            r#"In RStudio, put the cursor on a line and press Ctrl+Enter. RStudio sends that line to the Console, R runs it, and the cursor moves to the next line, so you can press Ctrl+Enter again and step through the script. Select several lines first and Ctrl+Enter runs all of them.

Ctrl+Shift+S runs the whole file from top to bottom; RStudio calls this Source. There is also a Run button and a Source button at the top of the script pane that do the same. On a Mac, use Cmd instead of Ctrl.

Outside RStudio you can run a script from a terminal with the Rscript command followed by the file name. That is how scripts are run automatically, for instance every night.

Running line by line is the best way to learn: you see what each line does before going on. When something goes wrong, the last line you ran is where to look."#
        }
        ("Rules", "Packages first") => {
            r#"A package is a set of extra functions someone else wrote, such as ggplot2 for plots or readxl for reading Excel files. You install a package once on your computer, but you must load it with library() in every R session where you use it.

Put all the library() lines together at the very top of the script. Anyone who opens it then sees at once which packages it needs, and every function is ready before a line uses it.

Do not put install.packages() in the script itself. Installing is something you do once, in the Console; leaving it in the script makes it download the package again every time it runs.

A common mistake is to load a package halfway down the script, run the script on a fresh R, and get an error that a function could not be found. The function was fine: its package was just not loaded yet."#
        }
        ("Rules", "Capitals matter") => {
            r#"R treats a capital letter and a small letter as two different letters. So age, Age and AGE are three different names, and R will not guess that you meant the same thing.

This applies to everything: the names you make yourself, function names, column names and the words TRUE and FALSE. The function is mean(), not Mean(), and the value is TRUE, not True.

When you get an error saying an object or a function could not be found, look first at the capitals. It is the most common cause by far, especially with column names read from a file, which often start with a capital.

The easiest way to avoid this: use only small letters in the names you make, and use the tab key in RStudio to complete a name, so it is always typed the same way."#
        }
        ("Rules", "The arrow") => {
            r#"The arrow is a less-than sign followed by a minus sign. It takes the value on its right and stores it under the name on its left. From then on the name stands for that value, and you can use it in any later line.

RStudio types the arrow, with a space on each side, when you press Alt and minus together.

An equals sign also works for storing a value, and you will see it in other people's code. Most R users still use the arrow, because the equals sign has another job too: naming an argument inside a function's brackets. Using the arrow for one and the equals sign for the other keeps the two apart.

Storing a value under a name you already used replaces the old value without a warning. If the result of a script is suddenly wrong, check that you did not reuse a name further up."#
        }
        ("Rules", "Comments") => {
            r#"A comment is a note in the script for people, not for R. Everything from a # to the end of the line is skipped when the script runs. A comment can have a line of its own, or follow code on the same line.

Use comments to say why, not what. The code already shows what it does; a comment explains what it is for, or why you chose this way. A line saying that it removes the test rows, because they are not real customers, is more useful than one saying it filters the table.

R has no special sign for a comment over several lines. Put a # at the start of each line instead. In RStudio, select the lines and press Ctrl+Shift+C to add or remove the # on all of them at once.

That shortcut is also handy to switch off a few lines of code for a moment, without deleting them."#
        }
        ("Rules", "Quotes") => {
            r#"Text in R is written between quotes, double or single, as long as both ends match. The quotes tell R that this is text and not a name: "age" with quotes is three letters, while age without quotes is whatever you stored under that name.

A number in quotes is text too. "5" looks like a number but R treats it as text, so you cannot add 1 to it or take an average. This happens a lot with data read from files, when one odd value makes a whole column text.

To put a quote inside text, use the other kind around it, or put a backslash in front of it.

A missing closing quote is a classic mistake. R then thinks everything after it is still text, and the Console shows a plus sign while it waits for the end. Press Escape to stop, and add the missing quote."#
        }
        ("Rules", "Brackets") => {
            r#"R uses three kinds of brackets, each for its own job. Round brackets follow a function's name and hold what it works on, as in mean() or sum(). Square brackets pick values out of something, by position or by name. Curly brackets group several lines into one block, for instance the body of a function you write.

Every bracket you open must be closed with the same kind, in the right order: the last one opened is the first one closed.

RStudio helps: it types the closing bracket for you, and when the cursor is next to a bracket it highlights the matching one.

When a bracket is left open, R thinks the line is not finished. The Console shows a plus sign instead of the usual prompt and waits for more. Press Escape to get back, then count your brackets."#
        }
        ("Rules", "Counting from 1") => {
            r#"R numbers the values in a vector, a list or a table starting at 1. The first value is number 1, the second number 2, and the last one has the same number as the length.

Many other programming languages, such as Python, start at 0. If you have used one, this is an easy thing to get wrong in R, and the other way around.

Asking for position 0 does not give an error; it just gives an empty result, which can make a mistake hard to spot. Asking for a position past the end gives NA, R's sign for a missing value.

A minus sign in front of a position does the opposite of what you might expect from other languages: it leaves that value out, instead of counting from the end."#
        }
        ("Rules", "Names") => {
            r#"A name is what you store a value under with the arrow. It must start with a letter and can then hold letters, digits, dots and underscores. It cannot contain spaces or signs such as a minus, and it cannot start with a digit or an underscore.

Pick names that say what they hold: ages or sales_2024, not x or data2. You will read them again later, and a good name saves a comment.

Do not reuse the names of functions that come with R, such as c, mean or data. R often still works, but your code becomes confusing, and some lines break in odd ways.

A few words are reserved and cannot be names at all, such as if, for, function, TRUE and NA.

Column names read from a file sometimes break these rules, with spaces in them. R then needs backticks around the name to use it, which is one reason to tidy column names right after reading a file."#
        }
        ("Rules", "TRUE and FALSE") => {
            r#"TRUE and FALSE are R's two logical values: the answers to a yes-or-no question. Write them in full and in capitals, without quotes. true, True or "TRUE" in quotes are not the same.

R also accepts T and F as short forms, and you will see them in older code. Avoid them: T and F are ordinary names that anyone can store something else under. If a line further up happens to store a number under T, every later T means that number, and R gives no warning.

TRUE and FALSE themselves are reserved words. No one can change them, so they always mean what they say.

Many functions take a TRUE or FALSE to switch something on or off, such as removing missing values before an average. Writing it in full makes the line clear to anyone who reads it."#
        }
        ("Rules", "Unfinished lines") => {
            r#"A long command does not have to fit on one line. If a line stops at a point where R can see the command is not finished, R reads on to the next line. That happens after a comma, after a plus or another sign, or while a bracket is still open.

This lets you spread a long command over several lines, for example one argument per line, which is much easier to read.

It also explains the plus sign you sometimes see in the Console instead of the usual prompt. It means R is waiting for the rest of the command, often because of a missing bracket or quote. Press Escape to start again.

The reverse matters too: if a line is complete, R runs it as it is. So put the sign that joins two lines at the end of the first line, not at the start of the second. Otherwise R runs the first line on its own, and then gets confused by the second.

Normally you write one command per line. A semicolon lets you put two on one line, but there is rarely a good reason to."#
        }
        ("Rules", "Clear names") => {
            r#"Most R users write names in small letters, with an underscore between the words: total_sales, birth_year, mean_age. This is often called snake case.

Small letters only means you never have to remember where the capitals were. The underscore keeps words readable without spaces, which names cannot contain.

Make names describe what they hold. Short names such as x and y are fine for a number you use on the next line, but anything that lives longer should say what it is. Nouns suit values, such as ages; verbs suit functions you write, such as add_tax.

Whatever style you choose, use it the whole way through. A script that mixes totalSales, Total.sales and total_sales is hard to read and easy to get wrong, because R treats them as different names."#
        }
        ("Rules", "Spaces") => {
            r#"R does not care about spaces between the parts of a line, but people do. Code with even spacing is far easier to read, the way a text is easier to read with spaces between the words.

The usual habit: a space on each side of the arrow and of signs such as plus, minus, equals and comparisons; a space after a comma, never before it; and no space just inside a bracket or between a function's name and its round bracket.

You do not have to remember all this. RStudio's Code menu has Reformat Code, and the styler package lays out a whole script for you.

One place where a space does change the meaning: inside the arrow itself. A less-than sign and a minus sign with a space between them are not an arrow but a comparison with a negative number."#
        }
        ("Rules", "Indenting") => {
            r#"Code inside curly brackets, such as the body of a function, an if or a loop, moves two spaces to the right. The closing curly bracket goes on its own line, back at the left, under the start of the line that opened it.

Indenting shows the shape of the code at a glance: which lines belong together and where a block ends. R itself ignores it; it is only for people.

RStudio indents for you as you type. If the layout gets messy, select the lines and press Ctrl+I to fix the indentation.

Keep lines short too, under about 80 characters. A long line runs off the edge of the screen; break it after a comma, one argument per line."#
        }
        ("Rules", "No fixed folders") => {
            r#"setwd() tells R which folder to read files from and write them to. Writing it at the top of a script with a path from your own computer, such as your user name and Documents folder, means the script only works on your computer. On anyone else's, the folder does not exist.

An RStudio Project solves this. Make one with File, New Project, and keep the script and its data files in the project folder. Whenever you open the project, R starts in that folder, so a file name alone, or a path inside the project, is enough.

The here package goes one step further: it finds the project folder by itself, even when a script lives in a subfolder.

With a project you can move the folder, copy it to another computer or send it to a colleague, and the script still finds its files."#
        }
        ("Rules", "Start clean") => {
            r#"While you work, R keeps everything you made in the Environment, and packages stay loaded. After a while it is easy to depend on something that the script itself never makes, for instance a value you typed once in the Console.

The fix is to restart R often and run the script from the top. In RStudio, Session, Restart R, or Ctrl+Shift+F10, gives you a fresh R in a moment.

Some scripts start with a line that removes every stored value with rm(). It looks like a clean start but is not: loaded packages and changed settings stay, so the script can still depend on things it does not make.

It also helps to tell RStudio not to save the Environment when you close it, and not to load it again at the start: Tools, Global Options, General. Then every session starts clean, and the script is the only record of your work."#
        }
        ("Rules", "Repeatable chance") => {
            r#"Some functions use chance: picking a random sample, shuffling rows, splitting data into a training and a test part, or making up random numbers to try something out. Each run gives a different result.

Computers do not make true chance. They follow a fixed recipe that only looks random, starting from a number called the seed. set.seed() with a number of your choice, any number, sets that starting point. With the same seed, the same random steps give exactly the same result every time.

Call it once, near the top of the script or just before the first random step. Then anyone who runs your script gets the same sample and the same numbers you reported.

A common mistake is to change the order of the random steps, or add one, and wonder why the results changed. The seed fixes the whole sequence, so every random step after it depends on the ones before."#
        }
        ("Rules", "One job per script") => {
            r#"A single script that reads the data, cleans it, makes every table and draws every plot soon grows to hundreds of lines. It becomes slow to run and hard to find your way in.

Split it into a few scripts, each with one job, and number them in the order they run: 01_load.R, 02_clean.R, 03_plot.R. The numbers keep them sorted in the Files pane and show anyone the order at a glance.

A script can save its result to a file, such as a cleaned table, and the next script reads that file. Then you do not have to re-run the slow early steps every time you change a plot.

Keep all of them in one RStudio Project, together with the data, so they find each other's files."#
        }
        ("Rules", "Checking style") => {
            r#"You do not have to check every space and name by hand. Two packages do it for you.

lintr reads a script and lists places that break the usual style: a missing space, a line that is too long, a name with capitals, a value made but never used. It only points them out; you decide what to change. In RStudio its notes can appear next to the lines they are about.

styler changes the layout for you: it fixes spacing, indenting and line breaks in a whole file or a selection, and leaves what the code does unchanged. Once it is installed, it adds an entry to RStudio's Addins menu.

Both follow the tidyverse style guide, the habits most R users share. Install them once in the Console with install.packages(), like any other package."#
        }
        // ---- Operators page ----
        ("Operators", "Arithmetic") => {
            r#"Arithmetic operators do sums, as on a calculator: + adds, - subtracts, * multiplies, / divides and ^ raises to a power, so 2 ^ 3 is 2 times 2 times 2.

Two more are handy for whole numbers. %/% divides and drops the remainder: 7 %/% 2 is 3. %% gives just the remainder: 7 %% 2 is 1. The remainder tells you, for example, whether a number is even: an even number leaves 0 when divided by 2.

R follows the usual order of a sum: powers first, then multiplying and dividing, then adding and subtracting. So 2 + 3 * 4 is 14, not 20. Use round brackets to choose the order yourself; when in doubt, add brackets, they never hurt.

They work on a whole vector at once: multiply a vector by 10 and every value is multiplied. That is one of the things that makes R quick to work with.

A common mistake: numbers stored as text cannot be used in sums. R stops with an error about a non-numeric argument. Turn them into numbers first with as.numeric()."#
        }
        ("Operators", "Assignment") => {
            r#"An assignment stores a value under a name, so you can use it later. The usual way in R is the arrow: a less-than sign followed by a minus, pointing from the value to the name. Read it as "gets": x gets 5.

Once a value has a name, you can use the name anywhere you would use the value. Assign to the same name again and the old value is replaced; nothing warns you, so pick names you will not reuse by accident.

You can use the name on both sides: x gets x plus 1 takes the old value, adds 1, and stores the result under x again.

A single equals sign also works for assignment, and the arrow can point the other way too. Most R code uses the left-pointing arrow, so stick to that. Keep the single equals sign for naming arguments inside a function's brackets.

Do not confuse = with ==. One equals sign stores a value; two equals signs ask whether two values are the same.

In RStudio, Alt and minus together types the arrow with a space on each side."#
        }
        ("Operators", "Comparison") => {
            r#"Comparison operators ask a question about two values, and R answers TRUE or FALSE. > is greater than, < less than, >= greater than or equal to, <= less than or equal to, == equal to, and != not equal to.

Equal to is two equals signs. A single one would store a value instead of comparing.

Compare a vector with one value and you get one answer per value. That is how you pick out data: ask which ages are 18 or over, and use the TRUE and FALSE answers to keep the matching rows.

Text can be compared too. Capitals matter: apple and Apple are not equal.

Be careful comparing decimal numbers that come from a calculation. Computers store most decimals almost, not exactly, so 0.1 plus 0.2 is not exactly equal to 0.3. Use all.equal() for such comparisons.

And comparing with a missing value gives NA, not TRUE or FALSE: R cannot know the answer. Use is.na() to ask whether a value is missing."#
        }
        ("Operators", "Logical") => {
            r#"Logical operators combine TRUE and FALSE answers. & means and: both must be TRUE. | means or: at least one must be TRUE. ! means not: it turns TRUE into FALSE and FALSE into TRUE.

Their main use is combining questions about your data: ages over 15 and under 30, or people from Utrecht or Leiden. Each question gives one answer per value, and & or | combines them value by value.

Write the full question on both sides. Ages over 15 and under 30 must mention ages twice: ages over 15, and ages under 30. R cannot fill in the missing part the way we do in speech.

Use round brackets when you combine several, so the order is clear, and put ! before brackets to turn a whole question around.

You will also see && and ||, doubled. They take only one TRUE or FALSE on each side and are meant for if statements in your own functions. For questions about your data, use the single & and |."#
        }
        ("Operators", "Miscellaneous") => {
            r#"Some operators do not fit a group but you will use them all the time.

The colon makes a row of whole numbers: 1 colon 5 gives 1, 2, 3, 4, 5. It counts down too, if the first number is the larger one.

%in% asks whether values appear in a set of values. It gives one TRUE or FALSE per value on its left. It is the easy way to pick out several groups at once, such as all rows whose town is one of three towns, instead of writing three comparisons joined by |.

The dollar sign takes one part out of a list or one column out of a data frame, by its name.

The pipe, a vertical bar followed by a greater-than sign, passes the value on its left into the function on its right. It lets you write several steps one after the other, in the order they happen, instead of nesting brackets inside brackets. You will see it often in modern R code, and its older cousin %>% from the tidyverse packages.

A question mark before a name opens its help page: the quickest way to look anything up."#
        }
        // ---- Graphics page ----
        ("Graphics", "Plot") => {
            r#"plot() is the first plotting function to learn. Give it something and it draws a chart that suits it: two columns of numbers become a scatterplot, a single row of numbers becomes dots in order, and a factor becomes bars, one per group.

You change the look with named arguments between the brackets. main gives the plot a title, xlab and ylab name the two axes, col sets the colour, and type chooses between dots, lines or both.

After a plot is drawn you can add to it: lines() and points() draw more data on top, abline() draws a straight line such as an average, and legend() explains the colours. Each adds to the plot that is already there instead of starting a new one.

A common beginner mistake is to call plot() again to add something, and see the first plot disappear. plot() always starts a fresh chart; use the adding functions instead.

The plot appears in RStudio's Plots pane. If it looks squashed, make the pane bigger or press Zoom."#
        }
        ("Graphics", "Line") => {
            r#"A line chart puts points in order and joins them with lines. It is the chart for change over time: a temperature through the day, sales month by month, the weight of a child year by year. The line makes the rise and fall easy to follow.

In base R you draw one with plot() and its type argument set to the letter l, for line. The letter b draws both the dots and the lines, and o draws the lines through the dots. lines() adds a second line to a plot that is already drawn, for instance to compare two years.

The values along the bottom should be in order, usually dates or times. If they are not sorted, the line jumps back and forth and becomes a scribble.

Only use a line when the points belong together in a sequence. Joining the averages of unrelated groups, such as countries, suggests a trend between them that does not exist; use bars for those."#
        }
        ("Graphics", "Scatterplot") => {
            r#"A scatterplot draws one dot for each row of your data, with one measurement along the bottom and another up the side. Height against weight, price against size, hours studied against test score.

It answers the question: do these two go together? If the dots run upwards from left to right, the two rise together; downwards, one falls as the other rises; a shapeless cloud, there is no clear link. Odd dots far from the rest stand out at once, and they are often errors in the data.

In base R, plot() with two numeric columns draws a scatterplot. pch picks the shape of the dots and col their colour, which can also show a third thing, such as a group. abline() can add a straight line through the middle of the cloud.

Remember that two things going together does not prove that one causes the other. Ice cream sales and sunburn rise together, because both follow the sunny weather."#
        }
        ("Graphics", "Pie charts") => {
            r#"A pie chart is a circle cut into slices, one per group. Each slice's size shows that group's share of the whole, so all the slices together are 100 percent.

pie() draws one from a set of numbers, with a label for each slice. R starts at the right and goes round against the clock, unless you ask for clockwise.

Use a pie chart only for a few groups, two to five, that together make one whole, such as the share of votes per party. People are bad at comparing the sizes of angles, so with many slices, or slices of nearly equal size, the chart becomes hard to read.

For that reason R's own help page for pie() advises against them, and most people who work with data prefer a bar chart. Bars of different heights are much easier to compare than slices of different angles.

Never use a pie chart for values that do not add up to a whole, such as the average age per group."#
        }
        ("Graphics", "Bars") => {
            r#"A bar chart draws one bar per group, with the bar's height showing a number for that group: how many people per town, the sales per month, the average score per class. It is the most useful chart for comparing groups.

barplot() draws it from a set of numbers, one per bar, each with a name. table() counts how often each value appears, so barplot() of a table() shows how many of each group you have. With horiz the bars lie down instead of standing up, which leaves room for long labels.

When you have two groupings, such as sales per month for two shops, bars can stand side by side or be stacked on top of each other.

Bars should start at zero. A bar that starts higher makes small differences look large, which is a common way charts mislead.

Do not confuse a bar chart with a histogram. Bars compare separate groups; a histogram shows how one measurement is spread, and its bars touch."#
        }
        ("Graphics", "Histogram") => {
            r#"A histogram shows how the values of one measurement are spread out. R splits the range of values into equal steps, such as ages 20 to 25, 25 to 30, and so on, and draws a bar for each step whose height is the number of values in it.

hist() draws one from a single column of numbers. Its shape tells you a lot at once: where most values are, whether they are spread evenly on both sides or pile up at one end, whether there are two humps, and whether some values lie far away from the rest.

R chooses the number of bars by itself. breaks lets you ask for more or fewer: too few hide the shape, too many make it jagged. Try a few to see what the data really looks like.

Unlike a bar chart, the bars of a histogram touch, because the steps follow on from each other without gaps. And a histogram needs numbers: for groups such as towns, use a bar chart instead."#
        }
        ("Graphics", "Box plot") => {
            r#"A box plot sums up one measurement in a single picture. The thick line in the box is the median, the middle value. The box itself holds the middle half of all values: a quarter lie below it and a quarter above. The lines that stick out, called whiskers, reach to the lowest and highest values that are not too far away.

Values much further out are drawn as separate dots. They are worth a look: they can be real exceptions, or mistakes in the data.

boxplot() draws one. Its real strength is comparing groups: give it a measurement split by a group, such as salary by department, and it draws one box per group side by side. You see at once which group is higher and which is more spread out.

A box plot hides the number of values behind each box: a box made from five values looks just as solid as one made from five thousand. A strip chart or a histogram shows what lies inside."#
        }
        ("Graphics", "Strip chart") => {
            r#"A strip chart draws every single value as a dot along one line. Where a box plot or a histogram sums values up, a strip chart shows them all. It works best for small amounts of data, up to a few dozen values per group.

stripchart() draws one, and it can draw one strip per group, side by side, to compare them.

When several values are the same, their dots land on top of each other and look like one. The method argument fixes this: jitter shifts each dot a little at random so they all show, and stack piles equal values up in a column.

A strip chart is often drawn on top of a box plot, so you see both the summary and every value behind it. Use it when you have few values and want to hide nothing."#
        }
        ("Graphics", "ggplot2") => {
            r#"ggplot2 is a package, not part of R itself, and the most popular way to make plots in R. Install it once with install.packages(), then load it with library() in each session.

It builds a plot from parts. You start with ggplot(), give it your data frame, and say with aes() which column goes along the bottom, which up the side, and which decides the colour. Then you add a layer that draws the data, such as geom_point() for dots, geom_line() for lines or geom_bar() for bars, joined with a plus sign. More layers add titles, change the colours, or split the plot into small panels, one per group.

The result looks polished with no extra work, and the same pattern works for every kind of chart, so once you know it you can draw almost anything.

It works best with tidy data: a data frame with one row per observation and one column per measurement.

A common beginner mistake is to put the plus sign at the start of a new line instead of at the end of the previous one. R then thinks the plot is finished and does not see the rest."#
        }
        // ---- Statistics page ----
        ("Statistics", "Intro") => {
            r#"Statistics is describing a set of numbers in a few numbers, so you can understand and compare them without reading every value. R was made for exactly this, and the functions on this page are built in: nothing to install.

Two questions come first for any set of numbers. Where is the middle? That is the mean or the median. And how spread out are the values? That is the range, the percentiles, the standard deviation and the variance. A third question compares two sets of numbers: do they go up and down together? That is the correlation.

summary() answers the first two at once: the smallest and largest value, the mean, the median and the quartiles. It is a good first step with any new data.

All these functions take a vector of numbers, usually one column of a data frame, taken out with the dollar sign. And all give NA when a value is missing, unless you set na.rm to TRUE."#
        }
        ("Statistics", "Data set") => {
            r#"A data set is a collection of data, usually a table: one row per thing you measured, one column per measurement. In R that is a data frame.

R comes with dozens of small data sets for practice, ready to use without reading a file. The examples on this page use mtcars: 32 car models from a 1974 American magazine, with 11 measurements each, such as mpg (miles per gallon, how far the car goes on a gallon of fuel), cyl (the number of cylinders), hp (horsepower) and wt (weight, in thousands of pounds).

Type its name to use it. Type a question mark before the name to read what each column means. Other well-known ones are iris (measurements of flowers) and airquality (daily air measurements in New York).

Before any statistics, look at the data: dim() gives the number of rows and columns, names() the column names, head() the first rows and str() the type of every column. Statistics on the wrong column, or on numbers stored as text, give wrong answers or errors.

In mtcars the car names are not a column: they are the row names, shown at the left. rownames() gives them."#
        }
        ("Statistics", "Max and min") => {
            r#"max() gives the largest value and min() the smallest. range() gives both at once, which shows in one go how far apart the values lie.

They are the quickest check on new data. A weight of minus 3 or an age of 250 is a typing mistake, and max() and min() show it at once.

To know which row holds the largest value, use which.max(): it gives the position, not the value. With that position you can find the name of the row, such as the car with the most horsepower. which.min() does the same for the smallest.

If there is a tie, which.max() gives the first of them.

Like all these functions, they give NA when a value is missing, unless you set na.rm to TRUE."#
        }
        ("Statistics", "Mean, median, mode") => {
            r#"Three ways to say where the middle of a set of numbers is.

The mean is the average: all values added up and divided by how many there are. mean() gives it.

The median is the middle value when you sort the values: half are below it and half above. With an even number of values, it is halfway between the two in the middle. median() gives it.

The mean is pulled along by a few very large or very small values; the median is not. For 20, 22, 25 and 200, the mean is 66.75, like none of the values, while the median is 23.5. So for incomes, house prices and waiting times, where a few values are huge, the median often describes the typical case better. When mean and median are far apart, look for such values.

The mode is the value that occurs most often. R has no function for it: count the values with table() and take the most common one with which.max(). The mode is mostly useful for groups, such as the most common number of cylinders, rather than for measurements, where nearly every value is different."#
        }
        ("Statistics", "Percentiles") => {
            r#"A percentile is the value below which a given share of the values lies. The 75th percentile is the value that 75 percent of the values are below and 25 percent above. The median is the 50th percentile.

quantile() gives them. Without more, it gives five: the smallest value (0%), the 25th, the 50th, the 75th percentile, and the largest value (100%). Those three in the middle are called the quartiles, because they cut the values into four equal parts. Ask for any other percentile by giving a share between 0 and 1: 0.9 for the 90th.

Percentiles are how growth charts for children work: a child at the 90th percentile for height is taller than 90 out of 100 children of that age.

The distance between the 25th and the 75th percentile holds the middle half of the values. It shows the spread without being thrown off by a few extreme values, and it is what the box of a box plot draws.

For a small set of numbers, the percentiles fall between values, so R works them out by sharing the distance between neighbours. That is why they can have more decimals than the data."#
        }
        ("Statistics", "Standard deviation") => {
            r#"The standard deviation says how far the values typically are from the mean. A small one means the values lie close together; a large one means they are spread out. sd() gives it.

If every value is the same, it is 0. For 1, 5 and 9 it is 4: the values lie about 4 from their mean of 5.

It is in the same unit as the data: the standard deviation of weights in kilos is in kilos. That makes it easy to read next to the mean.

For data that forms the familiar bell shape, about two thirds of the values lie within one standard deviation of the mean, and about 95 out of 100 within two.

Compare spreads only between things measured in the same unit. A standard deviation of 1 is large for shoe sizes and tiny for house prices.

R divides by the number of values minus one, as is usual when your data is a sample from a larger group. So R's answer is a little larger than a calculator that divides by the number of values."#
        }
        ("Statistics", "Variance") => {
            r#"The variance is the standard deviation squared: another measure of how spread out the values are. var() gives it.

It is worked out by taking how far each value is from the mean, squaring those distances so that values below the mean do not cancel those above, and averaging them. The standard deviation is then the square root of the variance.

Because of the squaring, the variance is in squared units: for weights in kilos, square kilos. That makes it hard to read on its own, which is why people usually report the standard deviation instead.

You will still meet the variance often, because many statistical methods are built on it: it adds up neatly, which the standard deviation does not.

Like sd(), var() divides by the number of values minus one."#
        }
        ("Statistics", "Correlation") => {
            r#"A correlation is a number between minus 1 and 1 that says how strongly two measurements go up and down together. cor() gives it, for two columns of the same length.

Near 1: when one goes up, the other goes up too. Near minus 1: when one goes up, the other goes down; in mtcars, heavier cars go less far on a gallon of fuel. Near 0: no straight-line link.

As a rough guide, above 0.7 or below minus 0.7 is a strong link, and between minus 0.3 and 0.3 a weak one.

Give cor() a data frame of numbers and you get a table of correlations: every column against every other. The diagonal is always 1, since every column goes perfectly with itself. round() makes such a table easier to read.

The most important rule: correlation is not cause. Ice cream sales and drownings go up together, but both are caused by hot weather. A correlation tells you two things move together, never why.

And it only measures straight-line links. Two measurements can be strongly linked in a curve and still have a correlation near 0, so plot them too."#
        }
        // ---- Graphics sub-pages ----
        ("Plot", "Titles and labels") => {
            r#"A plot without a title and axis names makes the reader guess. plot() takes them as named arguments between its brackets: main for the title above the plot, xlab for the name under the bottom axis, and ylab for the name beside the side axis. Each is text, so it goes between quotes.

Without them, R uses the names of the columns you gave it, which are often short codes that only you understand.

Good axis names say what was measured and in which unit: Height in cm, not just height. A title says what the plot shows, not what kind of chart it is.

The same three arguments work for most other plotting functions too, such as hist(), barplot() and boxplot(). title() adds them to a plot that is already drawn."#
        }
        ("Plot", "Colours and shapes") => {
            r#"col sets the colour of the dots, lines or bars. Give it a colour name between quotes, such as red, steelblue or darkgreen; colors() lists all the names R knows. A number also works and picks from R's standard set of colours.

pch, short for plotting character, picks the shape of the dots: a number from 0 to 25. 1 is an open circle, R's default, 16 a filled circle, 17 a filled triangle and 15 a filled square.

cex sets the size. 1 is normal, 2 twice as big, 0.5 half the size.

Each of them can also take one value per dot, so you can colour or shape the dots by a group. Then add a legend, or nobody knows what the colours mean.

Choose colours that stay apart for people who see colours differently: red and green side by side are hard to tell apart for many men."#
        }
        ("Plot", "Adding to a plot") => {
            r#"plot() always starts a new, empty chart. To draw more on the same chart, use the functions that add instead.

lines() draws a line through extra points, for a second series. points() adds dots. abline() draws a straight line right across the plot: with h a flat line at that height, with v a standing line at that position, useful to mark an average or a limit. text() writes words at a point, and legend() adds a box that explains the colours or shapes.

They all draw on the last plot that was made, inside the axes it already has. If the new data lies outside those axes, it is cut off. Set the range when you first call plot(), with xlim and ylim, so there is room for everything you add later.

Run the plot() line and its adding lines together, top to bottom. Running an adding line on its own, with no plot yet, gives an error."#
        }
        ("Line", "Drawing one") => {
            r#"plot() draws dots by default. Its type argument changes that: the letter l, for line, joins the points with lines and leaves the dots out. The letter b draws both, and o draws the lines right through the dots.

Give plot() the times along the bottom first and the values second, such as months and sales. Give it only the values, and R uses the positions 1, 2, 3 along the bottom.

The times must be in order. R joins the points in the order they come in the data, so if the rows are not sorted, the line runs back and forth. Sort the data by time first.

When the times are dates, make sure they really are dates and not text, so R spaces them correctly and labels the axis with months or years."#
        }
        ("Line", "More than one line") => {
            r#"To compare two series, such as sales this year and last year, draw the first with plot() and add the second with lines(). Give the second a different colour with col, so the two can be told apart.

The plot's axes are set by the first series. If the second goes higher or lower, its line is cut off at the edge. Give plot() a ylim that covers both, from the lowest value of either series to the highest.

legend() then adds a small box that names each line next to its colour. You tell it where to go, such as topleft, the names, and the same colours you used for the lines.

More than four or five lines in one plot get hard to follow. Then it is clearer to draw a few small plots side by side, which ggplot2 does easily."#
        }
        ("Line", "Line styles") => {
            r#"lty, short for line type, changes how a line is drawn: 1 is solid, R's default, 2 dashed, 3 dotted. You can also write the words solid, dashed and dotted.

lwd, short for line width, makes a line thicker: 1 is normal, 2 twice as thick, 3 thicker still.

Styles help when a plot will be printed in black and white, or read by someone who sees colours differently: a dashed line and a solid one stay apart even without colour.

They also show what matters most. Draw the main series thick and solid and the comparison thin and dashed, and the eye goes to the main one first.

The same lty and lwd work for lines(), abline() and the outlines of most other charts."#
        }
        ("Scatterplot", "Drawing one") => {
            r#"Give plot() two columns of numbers of the same length, and it draws one dot for each pair: the first column along the bottom, the second up the side. Each dot is one row of your data, such as one person with their height and weight.

Put the measurement you think does the influencing along the bottom, and the one that responds up the side: hours studied along the bottom, test score up the side.

With a data frame you can also write the plot as a formula: the column for the side, a tilde, the column for the bottom, and the data frame. It reads as score explained by hours.

With thousands of rows the dots pile on top of each other into a black blob. Smaller dots, or colours you can see through, show where most of them are."#
        }
        ("Scatterplot", "Showing groups") => {
            r#"A scatterplot can show a third thing: which group each dot belongs to, such as men and women, or three kinds of plant. Give col one colour per dot, based on the group, and the groups show up as clouds of different colours.

The easiest way is to make the group column a factor. R numbers the groups 1, 2, 3, and giving col those numbers picks a different colour for each. pch can do the same with shapes, which also works in black and white.

Then add legend() to say which colour is which group. A colour code nobody can read is worse than none.

Coloured groups often tell more than the whole cloud: two groups that each rise can together look like no pattern at all, and the other way around."#
        }
        ("Scatterplot", "A trend line") => {
            r#"A trend line is the straight line through a scatterplot that comes closest to all the dots at once. It shows the general direction: how much the side value goes up, on average, for each step along the bottom.

lm() works out that line; the name stands for linear model. abline() then draws it on the scatterplot that is already there. Give lm() the same two columns as the plot, as a formula with the side column first.

The line only means something when the dots really lie roughly along a straight line. If they curve, or form a shapeless cloud, a straight line gives a false picture.

Be careful outside the range of your data. A line fitted to children aged 5 to 12 says nothing about the height of a 40-year-old."#
        }
        ("Pie charts", "Drawing one") => {
            r#"pie() takes a set of numbers, one per slice, and works out the shares by itself: you do not have to turn them into percentages first. The bigger the number, the bigger the slice.

labels gives each slice its name. If the numbers have names, R uses those. col sets the colours, one per slice, and main the title.

R starts at three o'clock and goes round against the clock. clockwise set to TRUE starts at twelve o'clock and goes with the clock, which most people find more natural.

The numbers must be parts of one whole and must not be negative. A pie of average ages, or of numbers that overlap, such as people who answered yes to several questions, means nothing."#
        }
        ("Pie charts", "Percentages") => {
            r#"People cannot judge the size of a slice well. Is that one 30 percent or 35? Writing the percentage on each slice answers the question for them.

Work out the shares first: divide each number by the total and multiply by 100, or let prop.table() do the dividing. round() then drops the long decimals. paste() joins each group's name and its percentage into one label, such as Yes 62%, and you give those labels to pie().

Because of the rounding, the percentages may add up to 99 or 101. That is normal, but readers do notice, so mention it if it matters.

If you find you need the numbers on every slice for the chart to make sense, that is a sign a table or a bar chart would serve better."#
        }
        ("Pie charts", "Bars instead") => {
            r#"Anything a pie chart shows, a bar chart shows too, and it is easier to read. Eyes compare the heights of bars side by side far more precisely than the angles of slices round a circle.

The difference is clearest with many groups, or with groups of nearly equal size. In a pie, 23 and 26 percent look the same; as bars, the difference is plain. Bars can also be sorted from big to small, and they keep working with ten or twenty groups.

R's own help page for pie() says so too, and recommends bar charts or dot charts instead.

A pie still has one strength: it shows at a glance that the parts make one whole. For two or three groups, such as yes, no and do not know, it can be fine."#
        }
        ("Bars", "Counting groups") => {
            r#"The most common bar chart answers the question: how many of each? How many people per town, how many answers per choice.

table() counts how often each value appears in a column, and barplot() of that table draws one bar per value, as tall as its count. Two functions, one line.

The bars come in alphabetical order of the groups, or in the order of a factor's levels. For a chart that is easy to read, sort them from the biggest to the smallest with sort(), unless the groups have a natural order, such as small, medium and large.

barplot() wants the numbers already worked out. Giving it a raw column of text gives an error, and giving it a raw column of numbers draws one bar per row. Count first with table()."#
        }
        ("Bars", "Two groupings") => {
            r#"Sometimes there are two groupings at once: sales per month for two shops, or answers per question split by men and women. Make a table of counts with one grouping in the rows and the other in the columns, for instance with table() of two columns, and give it to barplot().

By default R stacks the bars: one bar per column, cut into pieces, one piece per row. That shows the totals well, but the pieces higher up are hard to compare because they do not start at the same height.

With beside set to TRUE the bars stand next to each other in little groups instead, all starting from zero, which makes every bar easy to compare.

legend.text adds a legend that says which colour is which row. Without it, the colours mean nothing to the reader."#
        }
        ("Bars", "Lying down") => {
            r#"With horiz set to TRUE the bars lie on their side, growing from left to right, with the group names down the left edge.

This helps when the names are long, such as countries or the full text of survey answers. Standing bars have to squeeze long names under each bar, where they overlap or get cut off; lying bars give each name a whole line.

R writes the names along the axis by default, which for lying bars means sideways. las set to 1 turns them upright, so they can be read without tilting your head. If they still do not fit, the plot needs a wider margin on the left, which par() can set.

Lying bars also suit many groups: a list of twenty is easier to read down the page than across it."#
        }
        ("Histogram", "Drawing one") => {
            r#"hist() takes one column of numbers, such as the ages of everyone in a survey. It splits the range from the smallest to the largest value into equal steps, counts how many values fall in each, and draws a bar for each step.

Along the bottom are the values, up the side the count, which R labels Frequency. The bars touch, because each step starts where the previous one ends.

It needs numbers. A column of text or a factor gives an error: for groups, use a bar chart instead.

A histogram is often the first plot to make of a new measurement, before any calculation. It shows at once whether the numbers look sensible, and whether there are values that cannot be right, such as an age of 250."#
        }
        ("Histogram", "Number of bars") => {
            r#"R chooses how many bars to draw with a fixed rule that works well for many datasets. breaks lets you choose yourself: give it a number, and R uses roughly that many bars, rounded to steps that make nice axis labels.

The number changes what you see. Too few bars, and everything blurs into one lump; too many, and the chart becomes a jagged comb in which every small gap looks important.

There is no single right number. Try a few, such as 5, 20 and 50, and see which shape stays the same: that is the real shape of your data, the rest is noise.

breaks can also take the exact edges of every step, such as every 10 years of age, when the steps should have a meaning of their own."#
        }
        ("Histogram", "Reading the shape") => {
            r#"Look first at where the highest bars are: that is where most values lie, the usual value.

Then look at the two sides. If they fall away evenly, like a hill or a bell, the values are spread evenly around the middle, and the average describes them well. If one side runs out much further, as with incomes where a few people earn far more than the rest, the data is called skewed. The average is then pulled towards the long side, and the median describes the usual value better.

Two hills instead of one often mean two groups are mixed in the data, such as the heights of men and women together.

Finally, look for lonely bars far from the rest. They are rare values or mistakes, and worth checking before any calculation."#
        }
        ("Box plot", "Reading the box") => {
            r#"Sort all values from low to high. The thick line inside the box is the median: the middle value, with half of all values below it and half above.

The box runs from the value a quarter of the way up to the value three quarters of the way up, so it holds the middle half of all values. A short box means most values are close together; a tall box means they are spread out.

The lines above and below the box, the whiskers, reach to the highest and lowest values that are not too far away from the box. Too far means more than one and a half times the height of the box.

If the median line sits in the middle of the box and the whiskers have equal length, the values are spread evenly. A line close to one end, or one long whisker, means the values run out further on that side."#
        }
        ("Box plot", "Comparing groups") => {
            r#"A box plot is at its best side by side. Give boxplot() a measurement and a group as a formula, such as salary explained by department, together with the data frame, and it draws one box per department along the bottom, all on the same scale.

At a glance you see which group has the highest middle value, which is the most spread out, and which has odd values. That is hard to see in a table of averages.

The boxes appear in alphabetical order of the groups, or in the order of a factor's levels. Set the levels yourself when the groups have a natural order, such as small, medium and large.

Different groups often have very different numbers of values behind them. A box plot does not show that, so check with table() how many there are in each group."#
        }
        ("Box plot", "Odd values") => {
            r#"Values far away from the box, beyond the whiskers, are drawn as separate dots. Far away means more than one and a half times the height of the box above the box or below it. Such values are often called outliers.

A dot is not automatically wrong. Some people are really much taller, and some days really have much more rain. But odd values are also where typing errors, wrong units and test entries show up, such as a height of 1.75 among heights written in centimetres.

So look at each one and decide: is it real, or a mistake? Fix mistakes in the data. Never delete real values just because they spoil the picture.

boxplot.stats() gives the odd values as numbers, so you can find the rows they come from."#
        }
        ("Strip chart", "Drawing one") => {
            r#"stripchart() takes a column of numbers and draws one dot per value along a single line, lying down by default. Nothing is summed up or counted: what you see is the data itself.

Like boxplot(), it can take a measurement split by a group, and then draws one strip per group, so you can compare them dot by dot. vertical set to TRUE stands the strips up.

It suits small datasets, from a handful of values up to a few dozen per group, such as the results of a small experiment. There a box plot or a histogram would sum up too few values to be trusted, and showing every one is more honest.

With hundreds of values the dots merge into a solid bar; then a histogram or a box plot is the better choice."#
        }
        ("Strip chart", "Overlapping dots") => {
            r#"When two values are the same, or very close, their dots land in exactly the same place, and three equal values look like one. That hides how many values there really are.

method changes how equal values are drawn. The default, overplot, draws them on top of each other. jitter moves each dot a small random distance sideways, away from the line, so they all show. stack piles equal values up in a little column, like a very simple histogram.

Jitter is the most common choice. Because it is random, the dots move a little every time you draw the plot; set.seed() before the plot keeps them in place.

Jitter only moves the dots across the strip, never along it, so their values stay exactly right."#
        }
        ("Strip chart", "On a box plot") => {
            r#"A box plot shows a summary, a strip chart shows every value. Drawn together, you get both: the box tells you the middle and the spread, and the dots show how many values there are and where they really lie.

Draw the box plot first. Then call stripchart() with the same data, with add set to TRUE so it draws on the box plot instead of starting a new plot, and with vertical set to TRUE so the dots stand up like the boxes. Use jitter so the dots do not hide each other.

The box plot already draws its odd values as dots, so they then show twice. Turning off the box plot's own dots, with outline set to FALSE, avoids that.

This combination is popular in reports: honest about the data, and still easy to read."#
        }
        ("ggplot2", "Getting started") => {
            r#"ggplot2 is a package, so it is not part of R when you first install it. Install it once, in the Console, with install.packages() and its name in quotes. R downloads it from the internet, which takes a minute.

Then load it with library() at the top of every script that uses it, and in every new session. Without that line, R does not know ggplot() and says the function could not be found.

ggplot2 is part of the tidyverse, a set of packages that work well together. Installing and loading tidyverse gives you ggplot2 along with packages for reading and tidying data.

Its plots look different from base R's: a grey background with white grid lines by default. That is only the standard look; it is easy to change."#
        }
        ("ggplot2", "The three parts") => {
            r#"Every ggplot2 plot needs three things.

First, the data: a data frame, given to ggplot(). ggplot2 always works with data frames, one row per observation.

Second, the mapping, written with aes(), short for aesthetics. It says which column goes where: which along the bottom, which up the side, and optionally which decides the colour, the shape or the size. Column names go in without quotes.

Third, a geom, the layer that draws: geom_point() for dots, geom_line() for lines, geom_bar() and geom_col() for bars, geom_histogram() and geom_boxplot() for those charts. You add it to ggplot() with a plus sign.

Changing the kind of chart means swapping only the geom; the data and the mapping stay the same.

A common mistake is to put a fixed colour, such as blue, inside aes(). ggplot2 then treats it as a group named blue and draws it in its own red. A fixed colour goes outside aes(), straight in the geom."#
        }
        ("ggplot2", "Adding layers") => {
            r#"A ggplot2 plot grows by adding parts with plus signs. After the geom you can add, for example:

labs() for the title and the axis names. A scale function, such as scale_colour_manual(), to choose the colours yourself. A theme, such as theme_minimal() for a clean white look, or theme() to change any detail. facet_wrap() to split the plot into small panels, one per group, all on the same scale: a powerful way to compare many groups.

Several geoms can be layered too: dots with a line through them, or a box plot with the dots on top.

Put each plus sign at the end of a line and start the next part on a new line. If the plus is at the start of a line, R thinks the plot ended on the line before and runs it without the rest.

You can store a plot under a name with the arrow, add to it later, and save it as an image file with ggsave()."#
        }
        ("ggplot2", "Statistical Functions") => {
            r#"Every layer in ggplot2 has two halves: a stat, which works something out from your data, and a geom, which draws the result. Usually you only write the geom, and it picks its own stat.

geom_histogram() uses stat_bin(): it sorts the values into bins and counts them, and those counts become the bar heights. geom_bar() uses stat_count(), geom_boxplot() uses stat_boxplot(), and geom_point() uses stat_identity(), which works nothing out and draws your values as they are.

You can also write the stat yourself, such as stat_summary() to draw the mean of each group, or stat_smooth() to add a trend line. A stat function draws with its usual geom unless you say geom = and another one.

Knowing the stat explains what you see: why a bar chart needs no y (stat_count() makes it), or why a histogram changes when you change bins.

The tiles on this page list the stat functions, grouped by what they do. Each one says which geom goes with it."#
        }
        ("Scatterplot", "Functions") => {
            r#"Making a scatter plot with ggplot2 takes three functions: ggplot() with your data, aes() to say which column goes along the bottom and which up the side, and geom_point() to draw the dots.

Everything else is optional and is added with plus signs: a trend line, labels, reference lines, other scales, a different look, or one small panel per group.

The page this tile opens lists those functions in tables, grouped by what they are for. Every function name there is a link: it explains what the function does, how to use it, the usual mistakes, and shows an example with the picture it draws.

The other tiles on this page use plot(), from base R. ggplot2 is a package you install once; it takes more typing for a first plot, but adding to a plot stays simple and the result looks polished."#
        }
        // ---- ggplot2 tile pages ----
        ("ggplot2: Statistical Functions", "stat_bin()") => {
            r#"stat_bin() cuts the range of a measurement into equal steps, called bins, and counts how many values fall in each. The counts become the heights of the bars. It is what geom_histogram() uses behind the scenes.

Use bins = to say how many bins, or binwidth = to say how wide each one is. Without either, ggplot2 uses 30 bins and prints a message telling you to pick a better value.

The number of bins changes the picture: too few hide the shape, too many make it ragged. Try a few.

It is only for numbers that can take any value, such as a temperature or a weight. For groups or whole numbers with few values, use stat_count()."#
        }
        ("ggplot2: Statistical Functions", "stat_count()") => {
            r#"stat_count() counts how many rows there are for each different value of x, and draws a bar for each value as tall as its count. It is what geom_bar() uses.

You give only x: the counting makes y for you. If you give a y as well, ggplot2 stops with an error, because the height is already decided.

If your table already holds the numbers you want as bar heights, do not count: use geom_col(), or stat_identity(), which draws the numbers as they are.

A common mistake is counting a column of numbers with many different values, such as a weight: you get a forest of thin bars. That is a job for stat_bin()."#
        }
        ("ggplot2: Statistical Functions", "stat_density()") => {
            r#"stat_density() draws the spread of a measurement as a smooth curve instead of bars: a smoothed-out histogram. It is what geom_density() uses.

Where the curve is high, many values lie close together; where it is low, few do. The area under the whole curve is 1, so the numbers up the side are not counts, only heights to compare.

Kernel density estimation is the name of the method: around every value it places a small bump, and adds all the bumps up into one curve.

adjust = makes the curve smoother (above 1) or more detailed (below 1). Like the bins of a histogram, try a few.

Curves are handy for comparing groups: give each group a colour with fill = in aes() and add alpha = 0.5 so they show through each other."#
        }
        ("ggplot2: Statistical Functions", "stat_bin2d() / stat_binhex()") => {
            r#"With thousands of rows, a scatterplot becomes one black blob: the dots hide each other. Two-dimensional binning cuts the plot into a grid of tiles and colours each tile by how many points fall in it, so you see where the points crowd together.

stat_bin2d() uses squares (it goes with geom_bin2d()); stat_binhex() uses hexagons (with geom_hex()), which often look smoother. bins = sets how many tiles across.

stat_binhex() needs the extra package hexbin: install it once with install.packages("hexbin").

The colour key shows the count per tile; light means many. Newer ggplot2 also spells them stat_bin_2d() and stat_bin_hex()."#
        }
        ("ggplot2: Statistical Functions", "stat_ydensity()") => {
            r#"stat_ydensity() works out the same smooth curve as stat_density(), but for each group separately and turned on its side, mirrored left and right. The result is a violin plot, and it is what geom_violin() uses.

Wide parts of the violin are where many values lie; thin parts where few do. Where a box plot shows only five numbers, a violin shows the whole shape, such as two humps.

Put the groups on x and the measurement on y. A popular pair: a violin with a narrow box plot inside it."#
        }
        ("ggplot2: Statistical Functions", "stat_summary()") => {
            r#"stat_summary() works out a summary of the y values at each x, such as the mean of each group, and draws that instead of every value.

fun = mean draws the mean; fun = median the middle value. fun.data = mean_se draws the mean with a bar for its uncertainty. geom = chooses how it is drawn: "point", "bar", "line" or "errorbar".

Without any fun, it uses mean_se and prints a message saying so.

A good habit is to draw the dots too, as in the example: the mean alone can hide that a group has only two cars, or one far-off value."#
        }
        ("ggplot2: Statistical Functions", "stat_smooth()") => {
            r#"stat_smooth() draws a trend line through a cloud of points, so you see the general direction past the scatter. It is what geom_smooth() uses.

method = says how: "lm" for a straight line, "loess" for a curve that bends with the data, "gam" for a curve that suits large data sets. Without method, ggplot2 picks one and prints a message saying which; giving method and formula = y ~ x keeps it quiet.

The grey band shows how sure the line is: wide where there are few points. se = FALSE leaves it out.

A trend line shows that two things go together, not that one causes the other."#
        }
        ("ggplot2: Statistical Functions", "stat_quantile()") => {
            r#"A straight trend line from stat_smooth() goes through the middle of the points on average. stat_quantile() instead draws lines that split the points into shares: by default one with a quarter of the points below it, one with half, and one with three quarters. That is called quantile regression; it is what geom_quantile() uses.

quantiles = chooses the lines, such as c(0.1, 0.9) for the bottom and top tenth.

It needs the extra package quantreg: install it once with install.packages("quantreg").

Lines that spread apart show that the points scatter more at one end."#
        }
        ("ggplot2: Statistical Functions", "stat_sum()") => {
            r#"When many rows have exactly the same x and y, their dots lie on top of each other and look like one. stat_sum() counts the rows at each spot and draws a bigger dot where there are more. It is what geom_count() uses.

The size legend, called n, says how many rows a dot of that size stands for.

It works best when x and y take only a few values, such as whole numbers. For many different values, try stat_bin2d() or move the dots apart a little with geom_jitter()."#
        }
        ("ggplot2: Statistical Functions", "stat_boxplot()") => {
            r#"stat_boxplot() works out the five numbers a box plot is drawn from, for each group: the smallest value, the value a quarter of the way up, the middle value, the value three quarters up, and the largest. Values far outside the box are marked as dots of their own. It is what geom_boxplot() uses.

The thick line is the middle value, and the box holds the middle half of the values. The whiskers reach to the furthest values that are not far out.

You rarely write stat_boxplot() yourself; geom_boxplot() does the same. Knowing it explains what the parts of the box mean."#
        }
        ("ggplot2: Statistical Functions", "stat_contour()") => {
            r#"stat_contour() draws lines that join points of equal height, like the height lines on a walking map. It is what geom_contour() uses.

It needs three columns: x and y for the place, and z for the height at that place, on a full grid of x and y values.

In the example the height is how common each combination of waiting time and eruption length is. The innermost rings mark the most common combinations: the geyser has two kinds of eruptions.

bins = sets how many lines. stat_density_2d() makes such lines straight from a cloud of points, without a z column."#
        }
        ("ggplot2: Statistical Functions", "stat_function()") => {
            r#"stat_function() draws the curve of a function instead of data. You give the function with fun =, and it works out y for many x values and joins them. It is what geom_function() uses.

Set the range of x with xlim(), as in the example, because there is no data to take it from.

fun = can be a built-in function such as dnorm, the bell curve, or one you write yourself, such as function(x) x^2. Extra settings go in args = list(...), for example args = list(mean = 20, sd = 5).

Handy for drawing a bell curve over a histogram, to compare your data with it."#
        }
        ("ggplot2: Statistical Functions", "stat_qq()") => {
            r#"stat_qq() makes a quantile-quantile plot, or Q-Q plot. It sorts your values and puts each one against where it would lie if the values followed a bell curve.

If the values do follow a bell curve, the dots lie on a straight line. stat_qq_line() draws that line for you to compare with.

Dots that bend away at the ends mean more far-off values than a bell curve has; an S-shape means the values lean to one side.

Give the column as sample = in aes(), not as x.

Many statistical tests assume a bell curve; a Q-Q plot is the quick way to check."#
        }
        ("ggplot2: Statistical Functions", "stat_ecdf()") => {
            r#"stat_ecdf() draws a line that climbs from 0 to 1. At each value along the bottom it shows the share of the data that is that value or smaller. The long name, empirical cumulative distribution function, means just that: the running share, worked out from your own data.

Read it like this: go to 20 along the bottom, up to the line, and across to the side: about 0.5, so about half the cars do 20 miles per gallon or less.

Steep parts are where many values lie close together. Unlike a histogram, it needs no bins, and lines for several groups compare well in one plot."#
        }
        ("ggplot2: Statistical Functions", "stat_ellipse()") => {
            r#"stat_ellipse() draws an oval around a cloud of points, showing where most of them lie. With a colour per group in aes(), you get one oval per group.

By default the oval is drawn so that it would hold about 95 out of 100 points if the cloud had the shape of a bell curve in both directions. level = changes that, such as level = 0.5 for a tighter oval.

It shows at a glance whether groups overlap. It needs a fair number of points per group; with a handful the oval means little."#
        }
        ("ggplot2: Statistical Functions", "stat_identity()") => {
            r#"stat_identity() works out nothing: it draws your values just as they are in the table. It is the stat of geom_point(), geom_line() and geom_col().

Use it when your data already holds the numbers you want to see, such as a total per person. Writing geom_bar(stat = "identity") is the same as geom_col().

Compare stat_count(), which counts rows: give it the table in the example and every bar would be 1 high, one row per person."#
        }
        ("ggplot2: Statistical Functions", "stat_align()") => {
            r#"stat_align() helps when you stack areas for several groups. Stacking means adding the heights of the groups at each x. That only works when every group has a value at the same x positions, and real data often does not: one shop is counted on Mondays, another on Tuesdays.

stat_align() works out every group at the same x positions, by reading between the points it has, so the areas sit neatly on top of each other.

geom_area() uses it already, so you seldom write it yourself. You only need to know it is there: it is why the stacked areas line up."#
        }
        ("ggplot2: Statistical Functions", "stat_connect()") => {
            r#"stat_connect() works out the path between neighbouring points, taken in the order of x. connection = "hv" goes across first and then up or down, a staircase; "vh" goes up or down first; "mid" changes halfway between two points; "linear" draws straight lines.

Use it for values that stay the same until they change, such as a price or a stock level: a staircase shows that honestly, where a sloping line would suggest a slow change.

geom_step() draws staircases too. stat_connect() is newer (ggplot2 4.0) and can pass its path to any geom, such as an area. In older ggplot2 it does not exist."#
        }
        ("ggplot2: Statistical Functions", "stat_contour_filled()") => {
            r#"stat_contour_filled() is stat_contour() with colour: instead of height lines it fills the band between two lines, each band in its own colour. Like a map that colours lowland green and mountains brown.

It needs x, y and z in aes(): z is the height at each spot. The data must be a complete grid, a z for every pair of x and y; scattered points do not work. For scattered points use stat_density_2d_filled().

bins sets how many bands, binwidth how tall each one is, breaks the exact heights. The legend lists each band as a range of heights. It is what geom_contour_filled() uses."#
        }
        ("ggplot2: Statistical Functions", "stat_density_2d()") => {
            r#"stat_density_2d() is stat_density() in two directions: it works out how crowded the points are at every spot of the plot, and draws rings around the crowded places, like the height lines on a map. Tight rings mean a steep peak: many points close together.

Use it on a scatterplot with many points, where dots hide each other, to see where most of them are. Draw the points first in a light colour, then the rings on top.

adjust makes the rings smoother (above 1) or more detailed (below 1). It is what geom_density_2d() uses; the older name stat_density2d() still works."#
        }
        ("ggplot2: Statistical Functions", "stat_density_2d_filled()") => {
            r#"stat_density_2d_filled() works out the same crowding as stat_density_2d(), and fills the bands between the rings with colour instead of drawing only the rings. Bright colours mark where the points are most crowded.

Filled bands are easier to read than thin rings, especially for a reader who is new to them. The points are not drawn; add geom_point() on top in a light colour if you want them.

contour_var sets what the bands measure: "density" by default, "count" for numbers of points, "ndensity" to scale the highest peak to 1. It is what geom_density_2d_filled() uses."#
        }
        ("ggplot2: Statistical Functions", "stat_manual()") => {
            r#"stat_manual() lets you write the calculation yourself. You give it a function with fun =; for each group the function gets that group's data as a table, with columns named x and y, and returns a new table. Whatever it returns is drawn.

Use it when no other stat works out what you need: the middle of each group, the first and last point, a line from one place to another.

The function must return a table with the columns the geom needs, such as x and y for points. It is new in ggplot2 4.0: in older versions it does not exist."#
        }
        ("ggplot2: Statistical Functions", "stat_qq_line()") => {
            r#"stat_qq_line() draws the straight line that belongs with stat_qq(). The points of a Q-Q plot lie on this line when the data is normal; the further they stray from it, the less normal the data.

The line goes through the points at a quarter and three quarters of the way, so a few odd values at the ends do not pull it away.

Give it the same aes(sample = ...) as stat_qq(), and add both layers. Points that curve away at both ends mean the data has more extreme values than a normal shape would."#
        }
        ("ggplot2: Statistical Functions", "stat_sf()") => {
            r#"stat_sf() prepares the shapes of a map for drawing: countries, regions, rivers or roads, kept in a table from the sf package with one shape per row. It works out how far the map stretches, so the axes fit.

It is what geom_sf() uses, and geom_sf() is how you normally draw a map. Calling stat_sf() by name needs geom = "sf" and coord_sf(), or you get a plain rectangle.

The sf package is installed once with install.packages("sf"). It reads map files such as shapefiles with st_read()."#
        }
        ("ggplot2: Statistical Functions", "stat_sf_coordinates()") => {
            r#"stat_sf_coordinates() finds one point inside each shape of a map, and gives it an x and a y. With that point you can put a dot, a number or a name in every country or region.

geom_sf_text() and geom_sf_label() use it to place names on a map, so you seldom call it yourself.

A map in longitude and latitude gives a warning that the points may not be exactly right, because the Earth is round. Moving the map onto a flat grid first with st_transform() avoids it."#
        }
        ("ggplot2: Statistical Functions", "stat_summary_2d()") => {
            r#"stat_summary_2d() cuts the plot into a grid of squares and works out a summary of a third column, z, for the points in each square, such as the mean price. The colour of each square shows that summary.

Use it to see how a third value changes across a crowded scatterplot: which mix of size and depth costs most.

It needs x, y and z in aes(). fun is the summary, "mean" by default; bins sets how many squares across. The legend says value, not the name of your column: set it with labs(fill = ...)."#
        }
        ("ggplot2: Statistical Functions", "stat_summary_bin()") => {
            r#"stat_summary_bin() is stat_summary() for a number along the bottom. stat_summary() summarises y at each separate x; with a measurement such as engine size, almost every x is different, so there is nothing to summarise. stat_summary_bin() first cuts x into bins, then works out a summary of y in each bin.

fun = mean gives the mean of each bin; bins or binwidth set the bins, 30 by default. geom = sets how it is drawn: "point", "col" or "line".

Without any fun it uses mean_se and prints a message saying so."#
        }
        ("ggplot2: Statistical Functions", "stat_summary_hex()") => {
            r#"stat_summary_hex() does the same as stat_summary_2d(), with hexagons instead of squares: it works out a summary of z, such as the mean, for the points in each hexagon and colours it by that summary.

Hexagons fit together without the long straight rows of squares, so patterns often look smoother.

It needs x, y and z in aes(), and the package hexbin, installed once with install.packages("hexbin"). fun is the summary, "mean" by default; bins sets how many hexagons across."#
        }
        // ---- group headings of the scatter plot's Functions page (scatter_functions.rs) ----
        ("Scatterplot: Functions", "Scatter plot functions") => {
            r#"A scatter plot in ggplot2 is built from layers, each added with a plus sign. Three functions are always needed; everything else is optional and added only when it helps.

The groups below go from what you must write to what you may add: a trend line, a fix for dots that hide each other, notes and reference lines, other scales, a different look, and one small panel per group.

Every function name is a link: it explains what the function does, how to use it, the usual mistakes, and shows an example with the picture it draws."#
        }
        ("Scatterplot: Functions", "Core Functions") => {
            r#"These three functions make every scatter plot, and none can be left out.

ggplot() says which data to use. aes(), inside it, says which column goes along the bottom (x) and which up the side (y). geom_point() draws one dot per row.

Without geom_point() you get an empty frame with axes; without aes() ggplot2 does not know where to put the dots."#
        }
        ("Scatterplot: Functions", "Optional Additional Functions") => {
            r#"These are the additions you will reach for most often, each one a layer added with a plus sign.

A trend line shows the direction of the dots; jitter or counting helps when dots pile on top of each other; labels and a theme make the plot ready to show others.

Each one appears again in the groups below, with the functions that do a similar job."#
        }
        ("Scatterplot: Functions", "Adding Trend Lines and Smoothing") => {
            r#"A trend line shows the direction of a cloud of dots: whether y goes up or down as x goes up, and whether in a straight line or a curve.

geom_smooth() and stat_smooth() draw the line through the middle of the dots, with a grey band for how sure it is. geom_quantile() draws lines below which a given share of the dots lie, so you see how the spread changes too.

A trend line describes the dots; it does not prove that one thing causes the other."#
        }
        ("Scatterplot: Functions", "Handling Overplotting (When Points Overlap Heavily)") => {
            r#"Overplotting means dots drawn on top of each other: ten cars with the same values look like one dot, and a big data set becomes a dark blob.

geom_jitter(), or position = "jitter", moves each dot a little at random so stacked dots show. geom_count() draws bigger dots where more rows share a spot. geom_bin2d() and geom_hex() cut the plot into squares or hexagons and colour each by how many dots fall in it.

Jitter for a few hundred rows; squares or hexagons for many thousands."#
        }
        ("Scatterplot: Functions", "Adding Annotations") => {
            r#"Annotations are notes on the plot that help a reader: a name next to a dot, a line at a target, a box around a group.

annotate() adds one note at a place you give. geom_text() and geom_label() write a column of your data at each dot. geom_hline(), geom_vline() and geom_abline() draw reference lines; geom_rug() small ticks along the axes; geom_segment() and geom_curve() lines or arrows from one point to another.

Use few: a plot full of notes is harder to read."#
        }
        ("Scatterplot: Functions", "Adjusting Scales and Coordinates") => {
            r#"Scales decide how values become places and colours; coordinates decide how the plot area itself is laid out.

scale_x_log10() suits values that range from very small to very large, such as incomes. scale_x_continuous() sets the numbers on an axis, scale_colour_gradient() and scale_colour_manual() the colours.

coord_flip() swaps the axes, coord_fixed() keeps one unit the same length on both, and coord_cartesian() zooms in without dropping any data."#
        }
        ("Scatterplot: Functions", "Styling and Themes") => {
            r#"Styling changes how the plot looks, not what it shows: background, grid lines, fonts and titles.

A complete theme such as theme_minimal(), theme_bw() or theme_classic() changes everything at once. theme() changes single parts, using element_text(), element_line(), element_rect() or element_blank() (to remove a part). labs() writes the title and the axis names.

Add a complete theme first and theme() after it, or the complete theme undoes your changes."#
        }
        ("Scatterplot: Functions", "Faceting (Splitting into Subplots)") => {
            r#"Faceting draws one small plot per group instead of one crowded plot, all with the same axes so they compare easily.

facet_wrap() splits by one column and wraps the panels into rows. facet_grid() splits by two columns at once, one for the rows of panels and one for the columns.

With many groups the panels become tiny; a few groups work best."#
        }
        // ---- group headings of the geom_ list (geoms::GeomList) ----
        ("geom_ layer", "The Main geom_ Functions") => {
            r#"Every function whose name starts with geom_ adds one layer to a plot: the thing that is drawn, such as dots, bars or a line. You add it to ggplot() with a plus sign, and you can add several on top of each other.

The functions are grouped by what they draw. Pick the group that fits the question you ask of your data: how two measurements go together (points), change over time (lines), how many of each (bars), or how the values are spread.

Every name is a link: it explains what the function draws, when to use it, the usual mistakes, and shows an example with the picture it draws."#
        }
        ("geom_ layer", "Points") => {
            r#"These geoms draw one dot per row: the scatterplot, for seeing whether two measurements go together.

geom_point() puts each dot exactly where its values are. geom_jitter() moves each dot a little at random, so dots that share a spot no longer hide each other.

A third column can decide the colour, shape or size of the dots, to show groups."#
        }
        ("geom_ layer", "Lines") => {
            r#"These geoms join points with lines.

geom_line() joins them from left to right, for change over time. geom_path() joins them in the order of the rows, for a route. geom_step() joins them as a staircase, for values that jump and then stay.

geom_segment() and geom_curve() draw separate lines from one point to another, each with its own start and end, such as arrows."#
        }
        ("geom_ layer", "Reference lines") => {
            r#"These geoms draw a line right across the plot, at a place you choose rather than from the data: a target, an average, or a limit.

geom_hline() draws a horizontal line at a y value, geom_vline() a vertical line at an x value, and geom_abline() a sloping line with a start height (intercept) and a slope.

Draw them in a soft colour or dashed, so they guide the eye without hiding the data."#
        }
        ("geom_ layer", "Bars") => {
            r#"These geoms draw bars, whose height shows an amount.

geom_bar() counts the rows of each group for you. geom_col() uses heights that are already in your data, such as a total per month. geom_histogram() cuts a measurement into equal steps and counts the values in each.

Bars should start at zero: a bar that starts higher makes small differences look big."#
        }
        ("geom_ layer", "Spread of the values") => {
            r#"These geoms show how the values of one measurement are spread: where most of them lie, how far they reach, and whether the shape is lopsided.

geom_boxplot() shows five numbers and any odd values; geom_violin() the whole shape, mirrored; geom_density() a smooth curve; geom_dotplot() one dot per value, stacked.

Box plots and violins compare groups side by side, with the groups along the bottom."#
        }
        ("geom_ layer", "Trend lines and uncertainty") => {
            r#"These geoms show a trend, and how sure it is.

geom_smooth() draws a line through the middle of the points, with a grey band for how sure it is.

geom_errorbar() and geom_linerange() draw a range around each value, such as from the lowest to the highest estimate: geom_errorbar() with short ends, geom_linerange() without. You give the ends yourself, with ymin and ymax."#
        }
        ("geom_ layer", "Areas and bands") => {
            r#"These geoms fill a space with colour.

geom_area() fills the space under a line, down to zero; several groups are stacked on top of each other. geom_ribbon() fills a band between a lower and an upper line, given as ymin and ymax, such as a range around a forecast.

A see-through fill (alpha) keeps lines and points behind the band visible."#
        }
        ("geom_ layer", "Tiles and grids") => {
            r#"These geoms draw rectangles.

geom_rect() draws rectangles from their four edges, such as a shaded period on a time line. geom_tile() draws equal tiles around centre points, the usual way to make a heatmap: one tile per pair of values, coloured by a third. geom_raster() is a faster geom_tile() for big, regular grids."#
        }
        ("geom_ layer", "Crowded points") => {
            r#"With thousands of points, a scatterplot becomes one dark blob. These geoms show where the points crowd together instead.

geom_hex() cuts the plot into hexagons and colours each by how many points fall in it; it needs the hexbin package. geom_density_2d() draws rings around the crowded places, like the height lines on a map."#
        }
        ("geom_ layer", "Text") => {
            r#"These geoms write text from a column of your data at each point, such as a name.

geom_text() writes plain text; geom_label() puts the text on a small box, easier to read over busy plots.

With many points the labels overlap. Label only a few, or use the ggrepel package, which pushes labels apart."#
        }
        ("geom_ layer", "Maps") => {
            r#"geom_sf() draws maps: countries, regions, rivers or roads, kept as shapes in a table from the sf package, one shape per row.

It sets the map's proportions by itself. Fill each shape by a column, such as the population, with aes(fill = ...).

The sf package is installed once with install.packages("sf"), and reads map files with st_read()."#
        }
        // ---- group headings of the stat_ list (stat_pages::StatList) ----
        ("ggplot2: Statistical Functions", "stat_*() functions") => {
            r#"Every function whose name starts with stat_ works something out from your data before anything is drawn: it counts, averages, smooths or summarises, and hands the result to a geom to draw.

Every geom_ has a stat behind it. geom_bar() counts with stat_count(); geom_point() uses stat_identity(), which changes nothing. So most of the time you use the stats without writing them.

You write a stat_ yourself when you want its result drawn another way, such as a count drawn as points instead of bars, or when no geom_ does the calculation you need.

The functions are grouped by what they work out. Every name is a link to its own page, and every line has an example with the picture it draws."#
        }
        ("ggplot2: Statistical Functions", "Counting") => {
            r#"These stats count rows. stat_count() counts how many rows have each value, such as each kind of car. stat_bin() first cuts a measurement into equal steps, then counts the values in each step: that is a histogram.

stat_bin2d() and stat_binhex() count in two directions at once, in squares or hexagons, for scatterplots with too many points to see. stat_sum() counts the points that land on exactly the same spot.

You give only the position, never a y: the count is the y."#
        }
        ("ggplot2: Statistical Functions", "Spread of the values") => {
            r#"These stats show how the values of one measurement are spread: where most of them lie, how far they reach, and whether the shape is lopsided.

stat_density() draws a smooth curve, stat_ydensity() the same curve as a violin per group, and stat_boxplot() the five numbers of a box plot. stat_ecdf() shows, for every value, the share of the data at or below it.

stat_qq() and stat_qq_line() go together: they test whether the data looks like the bell-shaped normal distribution."#
        }
        ("ggplot2: Statistical Functions", "Summaries") => {
            r#"These stats replace many values with one summary, such as the mean, so you see the middle instead of every point.

stat_summary() works out one summary of y for each separate x, such as the mean of each group. stat_summary_bin() first cuts x into bins, for a measurement along the bottom.

stat_summary_2d() and stat_summary_hex() cut the plot into squares or hexagons and colour each by the summary of a third column, such as the mean price.

fun = says which summary: mean, median, max, or your own."#
        }
        ("ggplot2: Statistical Functions", "Trend lines") => {
            r#"These stats draw a line through a cloud of points to show the trend: how y changes as x goes up.

stat_smooth() draws the line that follows the middle of the points, straight (method = "lm") or curved (method = "loess"), with a grey band showing how sure it is.

stat_quantile() draws lines below which a given share of the points lie, such as a tenth, a half and nine tenths: it shows how the spread changes, not only the middle. It needs the package quantreg."#
        }
        ("ggplot2: Statistical Functions", "Contours and ovals") => {
            r#"These stats draw lines or bands around places, like the height lines on a map.

stat_density_2d() and stat_density_2d_filled() work out where a cloud of points is most crowded, and draw rings or filled bands around those places.

stat_contour() and stat_contour_filled() do the same for heights you already have, given as a complete grid with x, y and z.

stat_ellipse() draws one oval around a cloud of points, holding most of them: one per group shows how the groups overlap."#
        }
        ("ggplot2: Statistical Functions", "Curves and paths") => {
            r#"These stats work out the line between points, or a curve with no data at all.

stat_function() draws a curve from a formula, such as the bell-shaped normal curve, by working out y for many values of x.

stat_connect() joins points as steps or straight lines; stat_align() works out several groups at the same x positions, so stacked areas fit on top of each other. geom_area() already uses stat_align() for you."#
        }
        ("ggplot2: Statistical Functions", "Maps") => {
            r#"These stats work with maps kept in the sf package: a table with one shape per row, such as countries or counties.

stat_sf() gets the shapes ready for drawing; geom_sf() uses it, and is the usual way to draw a map. stat_sf_coordinates() finds one point inside each shape, for a dot or a name; geom_sf_text() and geom_sf_label() use it.

The sf package is installed once with install.packages("sf")."#
        }
        ("ggplot2: Statistical Functions", "Raw data and your own") => {
            r#"These stats do no ready-made calculation.

stat_identity() changes nothing: the values are drawn as they are. It is the stat behind geom_point(), geom_line() and geom_col(). stat_unique() only drops rows that are exact copies, so a spot is drawn once.

stat_manual() runs a function you write yourself, on the data of each group, and draws whatever it returns: for any calculation the other stats do not make."#
        }
        ("ggplot2: Statistical Functions", "stat_unique()") => {
            r#"stat_unique() drops every row that is an exact copy of an earlier one, before the layer draws. Where ten rows share one spot, one dot is drawn instead of ten on top of each other.

That matters with see-through dots (alpha) or text: ten copies of a pale dot make it dark, and ten copies of a label look blurred.

You write it as stat = "unique" in a geom. Be careful: it hides how many points share a spot. To show that, use stat_sum() or geom_count() instead."#
        }
        ("ggplot2: Getting started", "Installing") => {
            r#"A package has to be installed on your computer once before you can use it. install.packages() with the package's name in quotes downloads ggplot2 from CRAN, R's official collection of packages, together with the other packages it needs.

It takes a minute and prints a lot of messages. That is normal; what matters is that it ends without an error.

Do it in the Console, not in your script. Installing is a one-time job, and a script that installs every time it runs wastes time and needs the internet.

In RStudio you can also use the Packages pane, bottom right: Install, type the name, and press Install.

Install again only to get a newer version, or after installing a new version of R itself, which starts with an empty set of packages."#
        }
        ("ggplot2: Getting started", "Loading") => {
            r#"Installing puts the package on your computer; loading makes its functions available in the session you are in. library() with the package's name, without quotes, loads it.

You have to load it again in every new R session, including after every restart. Put the library() line at the top of every script that makes a plot with ggplot2, so the script works from a fresh start.

If you forget, R says that it could not find the function ggplot. Nothing is wrong with your code: just load the package and run the line again.

Loading prints nothing when it works. If it says there is no package called ggplot2, it is not installed yet."#
        }
        ("ggplot2: Getting started", "The tidyverse") => {
            r#"The tidyverse is a set of R packages that share one style and work well together. ggplot2 is one of them. Others read files (readr), pick and change rows and columns (dplyr), tidy messy tables (tidyr) and work with text (stringr) and dates (lubridate).

Installing the package called tidyverse installs all of them at once, and loading it loads the most used ones, ggplot2 included. Many courses start that way.

When you load it, it prints a list of the packages it loaded and a few conflicts: functions with the same name as one in base R, such as filter(). That is a message, not an error.

You do not need the tidyverse to use ggplot2. Loading only ggplot2 is lighter, and enough for plots."#
        }
        ("ggplot2: The three parts", "Data") => {
            r#"ggplot2 always starts from a data frame, R's table, given to ggplot() as its first argument. It cannot plot loose vectors the way plot() can: put them in a data frame first.

It works best with tidy data: one row per observation, such as one person or one measurement, and one column per thing you measured. Everything you want to show, along an axis, as a colour or as panels, must be a column.

Data in wide form, with one column per year or per group, has to be turned into long form first: one column for the year and one for the value. The tidyr package does this with pivot_longer().

A group that should get its own colour works best as a factor or as text. A number makes ggplot2 use a colour scale that runs smoothly from light to dark instead of separate colours."#
        }
        ("ggplot2: The three parts", "Mapping with aes()") => {
            crate::pages::graphics_topic::AES_TERM.body
        }
        ("ggplot2: The three parts", "Drawing with geoms") => {
            crate::pages::graphics_topic::GEOM_TERM.body
        }
        ("ggplot2: Adding layers", "Titles") => {
            r#"labs(), short for labels, sets the words on the plot. title is the title above it, subtitle a smaller line below the title, x and y the names of the axes, and caption a note at the bottom, such as the source of the data.

It also sets the titles of legends: use the same name as in aes(), such as colour, to rename the legend for the colours.

Without labs(), ggplot2 uses the column names. Those are often short codes, such as hgt_cm, that mean nothing to a reader.

labs() is added with a plus sign like any other layer, so you can add it at the end, after the plot already looks right."#
        }
        ("ggplot2: Adding layers", "Themes") => {
            r#"A theme sets the look of everything that is not data: the background, the grid lines, the fonts and the position of the legend.

ggplot2 has a few complete themes you add with a plus sign. theme_grey() is the default with its grey background; theme_minimal() is clean and white; theme_bw() adds a black frame; theme_classic() looks like a plot from base R, with no grid. Each takes a base size, to make all the text bigger at once.

theme() changes single details on top of that, for instance legend.position to move the legend to the bottom or remove it.

Put the complete theme first and theme() after it. A complete theme added last resets everything, including the details you set before."#
        }
        ("ggplot2: Adding layers", "Panels per group") => {
            r#"facet_wrap() splits one plot into a row of small plots, one per group, such as one per country or one per year. All panels use the same axes, so they compare at a glance. This is often clearer than many colours in one crowded plot.

You give it the column that decides the panels, written after a tilde. ncol or nrow set how many panels go across or down.

facet_grid() does the same with two columns at once: one for the rows of panels and one for the columns, such as sex by age group.

Each panel shows only its own group's data. A group with very few rows gives an almost empty panel; check the counts first.

By default all panels share the same scales. scales set to free lets each panel fit its own data, but then the panels can no longer be compared by eye."#
        }
        ("ggplot2: Adding layers", "Saving") => {
            r#"ggsave() saves a plot as an image file. Give it a file name, and the ending decides the format: .png for an image, .pdf for print, .svg for a drawing that stays sharp at any size.

Without a plot named, it saves the last plot that was shown. You can also store a plot under a name with the arrow and give that name to ggsave().

width and height set the size, in inches by default; units can change that to cm. Set them on purpose: otherwise the size is taken from the Plots pane at that moment, so the file changes whenever you resize the pane. dpi sets the sharpness of an image; 300 is good for print.

The file goes into the working directory, which in an RStudio Project is the project folder."#
        }
        // ---- Statistics "Data set" page tiles (dataset.rs) ----
        ("Dataset", "Make a variable of the Dataset") => {
            r#"Many scripts start by storing the data set under a name of their own with the arrow, for instance mtcars stored as Data_Cars, and then work only with that name.

It keeps the original as it is. If you change mtcars itself, R quietly makes your own changed copy under the same name, and every later line that says mtcars gets that copy instead of the original. Working on a copy with a different name avoids the confusion.

It also makes the script easy to reuse. Read your own file into the same name instead, and every line after it works on your data without changes.

Storing it costs nothing extra: R does not really copy the data until you change one of the two.

Click the tile's name for the full explanation."#
        }
        // ---- ggplot2 stat_ function pages (stat_pages.rs) ----
        ("ggplot2: Statistical Functions: stat_bin()", "What it computes") => {
            r#"stat_bin() takes one numeric column, such as waiting times, and splits the range from the smallest to the largest value into equal steps, called bins. Then it counts how many values fall in each bin.

The result is a small new table, one row per bin. Besides count it holds density (the count scaled so all bars together have an area of 1), and ncount and ndensity (the same, scaled so the tallest bar is 1).

The geom then draws that table instead of your raw data. With bars that touch, it is a histogram."#
        }
        ("ggplot2: Statistical Functions: stat_bin()", "Main arguments") => {
            r#"bins sets how many steps to use. Without it ggplot2 uses 30 and prints a message asking you to choose a better number yourself.

binwidth sets how wide each step is instead, in the units of the data, such as 5 minutes. It is often easier to read than a number of bins. breaks gives the exact edges of every step.

boundary or center decide where the steps start, so that a step runs from 0 to 5 rather than from 2.5 to 7.5.

Try a few values: too few bins hide the shape, too many make it jagged."#
        }
        ("ggplot2: Statistical Functions: stat_bin()", "Using it") => {
            r#"geom_histogram() is geom_bar() with stat_bin() already inside, so for an ordinary histogram you never type stat_bin().

Use stat_bin() by name when you want the same counts drawn another way. With geom = "line" or geom = "point" you get a line through the tops of the bins, which compares several groups more clearly than overlapping bars.

after_stat() picks one of its computed columns for the y-axis, for instance after_stat(density) to put a density curve on the same scale."#
        }
        ("ggplot2: Statistical Functions: stat_count()", "What it computes") => {
            r#"stat_count() counts how many rows there are for each value of x. For x = number of cylinders it gives three counts: one for 4, one for 6, one for 8.

Next to count it computes prop, each value's share within its group.

Unlike stat_bin(), it does not split numbers into steps: every distinct value gets its own count. That is right for groups, and wrong for measurements with decimals, where almost every value is different."#
        }
        ("ggplot2: Statistical Functions: stat_count()", "Main arguments") => {
            r#"stat_count() needs only x. Giving it a y as well gives an error: the y is what it works out.

width sets how wide the bars are, as a share of the space for each group; 0.9 by default, which leaves a small gap.

weight, set in aes(), lets each row count for more than one, for example when a column already holds how many people a row stands for."#
        }
        ("ggplot2: Statistical Functions: stat_count()", "Using it") => {
            r#"geom_bar() is drawn with stat_count(), so geom_bar() with only an x counts for you. That is why geom_bar() needs no y.

For shares instead of counts, map y to after_stat(prop) and set group = 1, so the shares add up to one across all bars instead of within each.

If your data already holds the counts, use geom_col() instead: it skips the counting and draws the numbers as they are."#
        }
        ("ggplot2: Statistical Functions: stat_density()", "What it computes") => {
            r#"stat_density() works out a smooth curve of how the values of one numeric column are spread: high where many values lie, low where few do.

It places a small bell-shaped hill on every value and adds all the hills up. Where values crowd together, the hills pile up into a peak.

Besides density it computes count (density times the number of values) and scaled (density with the peak set to 1), handy when comparing groups of different sizes."#
        }
        ("ggplot2: Statistical Functions: stat_density()", "Main arguments") => {
            r#"adjust makes the curve smoother or more detailed. 1 is the default; 2 makes the hills twice as wide and the curve smoother; 0.5 follows more of the small bumps.

bw sets the width of the hills directly instead. kernel chooses their shape; "gaussian", the bell curve, is the default and almost always fine.

n sets at how many points along x the curve is worked out: 512 by default. trim = TRUE stops the curve at the smallest and largest value instead of letting it run out past them."#
        }
        ("ggplot2: Statistical Functions: stat_density()", "Using it") => {
            r#"geom_density() uses stat_density() for you, and is what you normally type.

Call stat_density() by name to draw the curve with another geom, such as geom = "line" for a curve without the filled area, or geom = "point".

To put a density curve over a histogram, give the histogram y = after_stat(density), so both use the same scale."#
        }
        ("ggplot2: Statistical Functions: stat_bin2d() / stat_binhex()", "What it computes") => {
            r#"These two split the plot area into a grid of tiles and count how many points fall in each tile: stat_bin2d() uses squares, stat_binhex() six-sided hexagons.

It is a histogram in two directions. The result is one row per tile with its count, and the geom colours each tile by that count.

Hexagons fit together more evenly than squares, so the picture looks less blocky."#
        }
        ("ggplot2: Statistical Functions: stat_bin2d() / stat_binhex()", "Main arguments") => {
            r#"bins sets how many tiles go across each axis: 30 by default. More bins show finer detail but fewer points per tile.

binwidth sets the size of a tile in the units of the data instead.

The colour scale shows the count. With very uneven counts, a few crowded tiles take the brightest colour and the rest all look dark; a colour scale on a log scale, set with the transform argument of the fill scale, keeps the quieter areas visible."#
        }
        ("ggplot2: Statistical Functions: stat_bin2d() / stat_binhex()", "Using it") => {
            r#"Use them when a scatterplot has so many points, thousands or more, that they merge into one dark blob. The colours show where most points really are.

geom_bin2d() and geom_hex() use these stats for you. The hexagons need the hexbin package installed.

In recent versions of ggplot2 the names are stat_bin_2d() and stat_bin_hex(), with an underscore. The old names still work, so code written either way runs."#
        }
        ("ggplot2: Statistical Functions: stat_ydensity()", "What it computes") => {
            r#"stat_ydensity() works out a density curve of the y values, separately for each group on the x-axis.

The curve is then drawn on its side and mirrored, which gives the outline of a violin: wide where many values lie, thin where few do.

It also computes violinwidth, how wide each violin should be drawn, and n, how many values each group has."#
        }
        ("ggplot2: Statistical Functions: stat_ydensity()", "Main arguments") => {
            r#"scale decides how the widths of the violins compare. "area", the default, gives every violin the same area; "count" makes groups with more values wider; "width" gives every violin the same maximum width.

trim = TRUE, the default, cuts each violin off at its smallest and largest value. With FALSE the tails run on past the data.

adjust and bw work as in stat_density(): a larger adjust gives a smoother outline."#
        }
        ("ggplot2: Statistical Functions: stat_ydensity()", "Using it") => {
            r#"geom_violin() uses stat_ydensity() for you, so you rarely type it.

Set scale = "count" when the groups differ a lot in size and you want that to show; otherwise a group of five values looks as solid as a group of five hundred.

Adding geom_boxplot(width = 0.1) inside the violins adds the median and quartiles."#
        }
        ("ggplot2: Statistical Functions: stat_summary()", "What it computes") => {
            r#"stat_summary() takes all the y values at each x and boils them down to a few numbers: a middle value, such as the mean, and usually a lower and an upper end.

Without any settings it uses mean_se(): the mean, and the mean minus and plus one standard error. It then prints a message saying so.

The result is one row per x, with y, ymin and ymax, which the geom draws."#
        }
        ("ggplot2: Statistical Functions: stat_summary()", "Main arguments") => {
            r#"fun gives the function for the middle value, such as mean or median. fun.min and fun.max give the functions for the lower and upper end, such as min and max.

fun.data does all three at once with a ready-made function: mean_se() for the standard error, or mean_cl_normal() for a 95 percent confidence interval (that one needs the Hmisc package).

geom sets how it is drawn: "pointrange" by default, a dot with a line; "bar", "line" or "errorbar" also work."#
        }
        ("ggplot2: Statistical Functions: stat_summary()", "Using it") => {
            r#"Use it to show averages per group straight from the raw data, for example the mean score per class, without making a table of averages first.

Two layers often go together: stat_summary(fun = mean, geom = "bar") for the bars, and stat_summary(fun.data = mean_se, geom = "errorbar") for the error bars.

Name the function you want. That makes clear what the dot means and keeps the message away."#
        }
        ("ggplot2: Statistical Functions: stat_smooth()", "What it computes") => {
            r#"stat_smooth() fits a line through the points that follows the general trend, and works out a band around it showing how sure that line is.

It computes y for the line, and ymin and ymax for the band, at 80 points along x. The band holds the true line with 95 percent confidence.

It needs two numeric columns, x and y."#
        }
        ("ggplot2: Statistical Functions: stat_smooth()", "Main arguments") => {
            r#"method chooses how the line is made. "lm" gives a straight line. "loess" a smooth curve that follows bends. Without a method, ggplot2 uses loess for fewer than 1000 points and "gam" for more, and prints a message saying which.

formula says what to fit, usually y ~ x. se = FALSE leaves the band out; level sets its confidence, 0.95 by default.

span, for loess only, sets how wiggly the curve may be: smaller follows more bends."#
        }
        ("ggplot2: Statistical Functions: stat_smooth()", "Using it") => {
            r#"geom_smooth() uses stat_smooth() for you, and is the usual way to write it.

Write method and formula yourself, such as method = "lm" and formula = y ~ x. You then know which line you are showing, and ggplot2 prints no message.

A trend line shows a pattern, not a cause. And far beyond the range of the data, any line is guesswork."#
        }
        ("ggplot2: Statistical Functions: stat_quantile()", "What it computes") => {
            r#"stat_quantile() fits lines below which a given share of the points lie. The middle line has half of the points below it and half above; a lower one has a quarter below, an upper one three quarters.

This is called quantile regression. Where a trend line follows the average, these lines follow the spread.

Lines that move apart along x show that the values grow more spread out."#
        }
        ("ggplot2: Statistical Functions: stat_quantile()", "Main arguments") => {
            r#"quantiles sets which lines to draw, as shares between 0 and 1. The default is a quarter, a half and three quarters.

formula sets the shape of the lines, y ~ x for straight lines.

method is "rq" by default, which comes from the quantreg package. That package has to be installed, or ggplot2 gives an error."#
        }
        ("ggplot2: Statistical Functions: stat_quantile()", "Using it") => {
            r#"Use it when the spread matters as much as the middle: incomes that spread out with age, or prices that vary more for bigger houses.

geom_quantile() uses stat_quantile() for you.

Draw it on top of geom_point(), so the reader sees which points the lines describe. Without enough points, the outer lines become unreliable."#
        }
        ("ggplot2: Statistical Functions: stat_sum()", "What it computes") => {
            r#"stat_sum() counts how many points land on exactly the same x and y. Each spot becomes one row with its count, n, and its share, prop.

That matters when values are rounded or are whole numbers: many rows then share the same spot, and normal dots hide how many lie on top of each other."#
        }
        ("ggplot2: Statistical Functions: stat_sum()", "Main arguments") => {
            r#"It needs only x and y.

The count is mapped to the size of the dot by default, so a spot with ten points gets a much bigger dot than a spot with one. scale_size_area() makes the dot's area match the count fairly.

To show shares instead of counts, map size to after_stat(prop)."#
        }
        ("ggplot2: Statistical Functions: stat_sum()", "Using it") => {
            r#"geom_count() uses stat_sum() for you, and is the usual way to write it.

Use it for data on a grid, such as survey answers on a scale from 1 to 5 against age groups, where geom_point() would show one dot for many people.

geom_jitter() is the other answer to the same problem: it spreads the stacked points out instead of growing one dot."#
        }
        ("ggplot2: Statistical Functions: stat_boxplot()", "What it computes") => {
            r#"stat_boxplot() works out, for each group, the numbers a box plot is drawn from: the median (middle), the lower and upper quartile (the box), and how far the whiskers go (ymin and ymax).

Values beyond the whiskers are collected as outliers and drawn as separate dots. It also works out the notches, for comparing medians."#
        }
        ("ggplot2: Statistical Functions: stat_boxplot()", "Main arguments") => {
            r#"coef sets how far the whiskers may reach: as a multiple of the box height, beyond the box. The default 1.5 is the usual rule; a larger value reaches further and shows fewer outliers.

geom sets how the numbers are drawn, "boxplot" by default.

The box always holds the middle half of the values; only the whiskers and outliers depend on coef."#
        }
        ("ggplot2: Statistical Functions: stat_boxplot()", "Using it") => {
            r#"geom_boxplot() uses stat_boxplot() for you.

One common use by name: stat_boxplot(geom = "errorbar", width = 0.3) added before geom_boxplot() draws short crossbars at the ends of the whiskers, which many readers expect.

Check how many values are behind each box. A box made from five values looks as solid as one made from five thousand."#
        }
        ("ggplot2: Statistical Functions: stat_contour()", "What it computes") => {
            r#"stat_contour() draws height lines, like the lines on a map, through a grid of values: every point on one line has the same height.

It needs a value z for every x and y on a regular grid. It then works out where z crosses each chosen height, and returns those crossings as lines, with level telling which height each line is."#
        }
        ("ggplot2: Statistical Functions: stat_contour()", "Main arguments") => {
            r#"It needs x, y and z in aes().

bins sets how many lines to draw; binwidth sets the step in height between them; breaks gives the exact heights. Set one of them, depending on whether you think in numbers of lines or in steps.

Map colour to after_stat(level) to colour each line by its height."#
        }
        ("ggplot2: Statistical Functions: stat_contour()", "Using it") => {
            r#"geom_contour() uses stat_contour() for you, and geom_contour_filled() fills the bands between the lines.

The data must be a complete, regular grid: one z for every combination of x and y. For loose points, use geom_density_2d() instead, which first works out such a grid itself.

faithfuld, which comes with ggplot2, is a ready-made grid to try it on."#
        }
        ("ggplot2: Statistical Functions: stat_function()", "What it computes") => {
            r#"stat_function() does not use your data. It takes a function, works out y for many values of x, and joins them into a curve.

So you can draw any formula: the normal bell curve, a straight line, an exponential growth curve.

By default it works out 101 points, enough for a smooth curve."#
        }
        ("ggplot2: Statistical Functions: stat_function()", "Main arguments") => {
            r#"fun is the function to draw, such as dnorm for the normal curve, or a function you write yourself.

args is a list of extra settings for that function, such as list(mean = 20, sd = 6).

xlim sets the range of x to draw over. Without it, the curve uses the range of the plot's x-axis, so with no data at all you must give xlim. n sets how many points are worked out."#
        }
        ("ggplot2: Statistical Functions: stat_function()", "Using it") => {
            r#"The usual use is a theoretical curve over real data: the normal curve over a histogram (with y = after_stat(density) on the histogram, so both share one scale), to see whether the data looks normal.

geom_function() is the same thing under a geom name; both work.

Each stat_function() draws one curve. Add several layers to compare curves, each with its own colour."#
        }
        ("ggplot2: Statistical Functions: stat_qq()", "What it computes") => {
            r#"stat_qq() sorts your values and pairs each one with the value it would have if the data followed a normal distribution exactly. Those pairs are drawn as points: theoretical along the bottom, your sample up the side.

It is the calculation behind a Q-Q plot, short for quantile-quantile plot."#
        }
        ("ggplot2: Statistical Functions: stat_qq()", "Main arguments") => {
            r#"It needs the column in aes() as sample, not as x or y: aes(sample = mpg).

distribution sets what to compare against: qnorm, the normal distribution, by default. Another one, such as qexp, works too; dparams gives its settings.

stat_qq_line() adds the straight line the points would follow if the data matched."#
        }
        ("ggplot2: Statistical Functions: stat_qq()", "Using it") => {
            r#"Read it like this: points close to the straight line mean the data is close to normal. Points that bend away at the ends mean longer or shorter tails than normal; an S-shape or a curve means the data is skewed.

Many statistical tests assume normal data, so a Q-Q plot is a quick check before using them.

geom_qq() and geom_qq_line() are the same under geom names."#
        }
        ("ggplot2: Statistical Functions: stat_ecdf()", "What it computes") => {
            r#"stat_ecdf() works out, for every value, the share of the data that is at or below it. The curve starts at 0 at the smallest value and climbs to 1 at the largest.

The name stands for empirical cumulative distribution function. In plain words: read off any value, and the curve tells you what share of the data is no larger."#
        }
        ("ggplot2: Statistical Functions: stat_ecdf()", "Main arguments") => {
            r#"It needs only x.

pad = TRUE, the default, adds a flat line at 0 before the first value and at 1 after the last, so the curve reaches the edges of the plot.

The result is in after_stat(ecdf), which is mapped to y for you. It is drawn as steps, because the share jumps at each value."#
        }
        ("ggplot2: Statistical Functions: stat_ecdf()", "Using it") => {
            r#"Use it to compare whole distributions of groups: map a group to colour and every group gets its own curve. A curve further to the right means larger values.

Unlike a histogram it needs no choice of bins, and every value shows.

Reading off is easy: the value where the curve crosses 0.5 is the median."#
        }
        ("ggplot2: Statistical Functions: stat_ellipse()", "What it computes") => {
            r#"stat_ellipse() draws an oval around a cloud of points in a scatterplot, sized so that it holds a given share of them if the cloud is shaped like a normal distribution.

The oval leans with the cloud: a tilted oval shows that the two measurements go together."#
        }
        ("ggplot2: Statistical Functions: stat_ellipse()", "Main arguments") => {
            r#"level sets how much the oval holds: 0.95 by default, 95 percent.

type chooses how it is worked out. "t", the default, is cautious with few points or odd values; "norm" assumes a normal distribution; "euclid" draws a circle.

segments sets how smooth the outline is, 51 points by default."#
        }
        ("ggplot2: Statistical Functions: stat_ellipse()", "Using it") => {
            r#"Map a group to colour, and each group gets its own oval, which shows at once whether groups overlap or lie apart.

Draw it on top of geom_point(), so the reader still sees the points.

With very few points per group the ovals are unreliable and can be very large; ggplot2 cannot draw one for fewer than three points."#
        }
        ("ggplot2: Statistical Functions: stat_identity()", "What it computes") => {
            r#"stat_identity() does nothing to the data: every value is drawn exactly as it is in the data frame.

That is the right choice whenever the data already holds what should be shown: the place of every point, the height of every bar."#
        }
        ("ggplot2: Statistical Functions: stat_identity()", "Main arguments") => {
            r#"It has no settings of its own. It passes x, y and everything else in aes() straight on to the geom.

Writing stat = "identity" inside a geom tells that geom to skip its usual calculation. geom_bar(stat = "identity") is exactly geom_col()."#
        }
        ("ggplot2: Statistical Functions: stat_identity()", "Using it") => {
            r#"geom_point(), geom_line(), geom_col() and geom_tile() use it already, which is why they draw your values as they are.

You mostly meet it in older code: geom_bar(stat = "identity") was the way to draw bars from given heights before geom_col() existed.

Seeing it helps to understand the other stats: every geom has a stat, and most of the time it is this one, which changes nothing."#
        }
        ("ggplot2: Statistical Functions: stat_align()", "What it computes") => {
            r#"stat_align() takes every x position that appears in any group, and works out each group's y at all of them by reading between its own points.

So every group has a value at the same places, which is what stacking needs."#
        }
        ("ggplot2: Statistical Functions: stat_align()", "Main arguments") => {
            r#"It has no settings of its own. It needs x and y, and something that splits the data into groups, such as fill = in aes().

With only one group there is nothing to line up, and it changes nothing."#
        }
        ("ggplot2: Statistical Functions: stat_align()", "Using it") => {
            r#"geom_area() uses it already, so stacked areas line up without you doing anything.

You would write stat = "align" only with a different geom, or to understand why areas from older ggplot2 versions looked jagged."#
        }
        ("ggplot2: Statistical Functions: stat_connect()", "What it computes") => {
            r#"stat_connect() sorts the points by x and adds the extra corner points needed to join them the way you ask.

For a staircase, every step gets a corner, so a plain line through the new points looks like steps."#
        }
        ("ggplot2: Statistical Functions: stat_connect()", "Main arguments") => {
            r#"connection sets the path: "hv" across then up or down, "vh" up or down then across, "mid" the change halfway, "linear" a straight line.

You can also give a small table of your own corner points, for any shape between two points."#
        }
        ("ggplot2: Statistical Functions: stat_connect()", "Using it") => {
            r#"Use it for values that jump and then stay, such as a price or a count of stock.

It is new in ggplot2 4.0. With an older ggplot2, use geom_step(), which draws the same staircase."#
        }
        ("ggplot2: Statistical Functions: stat_contour_filled()", "What it computes") => {
            r#"stat_contour_filled() cuts the heights in the grid into ranges, and works out the outline of the area that falls in each range.

Each area is filled with the colour of its range, from low to high."#
        }
        ("ggplot2: Statistical Functions: stat_contour_filled()", "Main arguments") => {
            r#"It needs x, y and z in aes(): z is the height at each spot.

bins sets how many bands, binwidth how tall each band is, and breaks gives the exact heights where one band ends and the next begins."#
        }
        ("ggplot2: Statistical Functions: stat_contour_filled()", "Using it") => {
            r#"geom_contour_filled() uses it for you.

The data must be a complete grid, a z for every pair of x and y. For a cloud of separate points, use stat_density_2d_filled() instead."#
        }
        ("ggplot2: Statistical Functions: stat_density_2d()", "What it computes") => {
            r#"stat_density_2d() places a small hill on every point and adds all the hills up into one landscape. Where many points lie close together, the landscape is high.

It then draws the height lines of that landscape as rings."#
        }
        ("ggplot2: Statistical Functions: stat_density_2d()", "Main arguments") => {
            r#"adjust makes the hills wider (above 1), for smoother rings, or narrower (below 1), for more detail.

h sets the width of the hills by hand, and n how fine the grid is that it works on."#
        }
        ("ggplot2: Statistical Functions: stat_density_2d()", "Using it") => {
            r#"geom_density_2d() uses it for you.

Draw the points first in grey, then the rings on top, so you see both. With few points, the rings can show shapes that are only chance."#
        }
        ("ggplot2: Statistical Functions: stat_density_2d_filled()", "What it computes") => {
            r#"stat_density_2d_filled() builds the same landscape as stat_density_2d() and cuts it into height ranges.

Each range becomes a filled band, coloured from low to high."#
        }
        ("ggplot2: Statistical Functions: stat_density_2d_filled()", "Main arguments") => {
            r#"adjust and h set how smooth the bands are, the same as for stat_density_2d().

contour_var sets what is measured: "density" by default, "count" for numbers of points, "ndensity" to scale each group's highest peak to 1."#
        }
        ("ggplot2: Statistical Functions: stat_density_2d_filled()", "Using it") => {
            r#"geom_density_2d_filled() uses it for you.

The bands cover the whole plot, so points drawn before it disappear. Add geom_point() after it, in a light colour, if you want them."#
        }
        ("ggplot2: Statistical Functions: stat_manual()", "What it computes") => {
            r#"stat_manual() works out nothing by itself. For each group it hands the group's data to your function and draws whatever comes back.

So it can compute anything you can write as a function."#
        }
        ("ggplot2: Statistical Functions: stat_manual()", "Main arguments") => {
            r#"fun is your function. It gets one group's data as a table, with columns named after the aesthetics, such as x and y, and must return a table.

args is a list of extra settings passed to your function."#
        }
        ("ggplot2: Statistical Functions: stat_manual()", "Using it") => {
            r#"Use it when no other stat makes the calculation you need, such as the middle of each group.

The returned table needs the columns the geom draws: x and y for points. It is new in ggplot2 4.0."#
        }
        ("ggplot2: Statistical Functions: stat_qq_line()", "What it computes") => {
            r#"stat_qq_line() works out the straight line along which the points of a Q-Q plot would lie if the data were normal.

It draws it across the range of the points."#
        }
        ("ggplot2: Statistical Functions: stat_qq_line()", "Main arguments") => {
            r#"It needs sample in aes(), the same column as stat_qq().

line.p sets the two points the line goes through: by default a quarter and three quarters of the way. fullrange = TRUE stretches it across the whole plot."#
        }
        ("ggplot2: Statistical Functions: stat_qq_line()", "Using it") => {
            r#"Add it after stat_qq(), with the same aes(), so the points and the line belong together.

Give it a colour, such as red, so it stands out from the points."#
        }
        ("ggplot2: Statistical Functions: stat_sf()", "What it computes") => {
            r#"stat_sf() passes the shapes of a map on to the geom, and works out how far they stretch in every direction, so the axes fit the map.

It changes nothing about the shapes themselves."#
        }
        ("ggplot2: Statistical Functions: stat_sf()", "Main arguments") => {
            r#"It needs a table from the sf package, with one shape per row. The shapes are found by themselves.

Called by name, it needs geom = "sf" to draw shapes, and coord_sf() to keep the map's proportions."#
        }
        ("ggplot2: Statistical Functions: stat_sf()", "Using it") => {
            r#"geom_sf() uses it for you, and adds coord_sf() too. That is the usual way to draw a map.

Fill each shape by a column with aes(fill = ...), such as the area or the population."#
        }
        ("ggplot2: Statistical Functions: stat_sf_coordinates()", "What it computes") => {
            r#"stat_sf_coordinates() works out one point for each shape on a map, and gives it as an x and a y.

The point always lies inside the shape, even for a shape bent like a crescent."#
        }
        ("ggplot2: Statistical Functions: stat_sf_coordinates()", "Main arguments") => {
            r#"fun.geometry chooses how the point is found. The default, st_point_on_surface from sf, makes sure it falls inside the shape.

sf::st_centroid finds the middle instead, which can fall outside an odd shape."#
        }
        ("ggplot2: Statistical Functions: stat_sf_coordinates()", "Using it") => {
            r#"geom_sf_text() and geom_sf_label() use it to put names on a map.

With longitude and latitude it warns that the points may be slightly off. Move the map onto a flat grid with st_transform() first."#
        }
        ("ggplot2: Statistical Functions: stat_summary_2d()", "What it computes") => {
            r#"stat_summary_2d() cuts the plot into a grid of squares, collects the z values of the points in each square, and works out one summary of them, such as the mean.

Each square is coloured by its summary."#
        }
        ("ggplot2: Statistical Functions: stat_summary_2d()", "Main arguments") => {
            r#"It needs x, y and z in aes().

fun is the summary, "mean" by default; median or max work too. bins sets how many squares go across, 30 by default, and binwidth how wide each is."#
        }
        ("ggplot2: Statistical Functions: stat_summary_2d()", "Using it") => {
            r#"Use it to see a third value over a crowded scatterplot.

The legend is called value; give it a proper name with labs(fill = "mean price"). Squares with few points can show odd summaries."#
        }
        ("ggplot2: Statistical Functions: stat_summary_bin()", "What it computes") => {
            r#"stat_summary_bin() cuts x into bins of equal width and works out one summary of the y values in each bin, such as the mean.

It draws one value per bin."#
        }
        ("ggplot2: Statistical Functions: stat_summary_bin()", "Main arguments") => {
            r#"fun gives the summary, such as mean or median; fun.min and fun.max give the ends of a range.

bins sets how many bins, 30 by default, and binwidth how wide each one is. geom = sets how it is drawn."#
        }
        ("ggplot2: Statistical Functions: stat_summary_bin()", "Using it") => {
            r#"Use it when x is a measurement with many different values, where stat_summary() would find nothing to summarise.

Without fun it uses mean_se and prints a message; name fun to keep it quiet."#
        }
        ("ggplot2: Statistical Functions: stat_summary_hex()", "What it computes") => {
            r#"stat_summary_hex() cuts the plot into hexagons, collects the z values of the points in each, and works out one summary of them, such as the mean.

Each hexagon is coloured by its summary."#
        }
        ("ggplot2: Statistical Functions: stat_summary_hex()", "Main arguments") => {
            r#"It needs x, y and z in aes().

fun is the summary, "mean" by default. bins sets how many hexagons go across, 30 by default, and binwidth how wide each is."#
        }
        ("ggplot2: Statistical Functions: stat_summary_hex()", "Using it") => {
            r#"It needs the hexbin package, installed once with install.packages("hexbin").

As with stat_summary_2d(), name the legend with labs(fill = ...), because it says value."#
        }
        ("ggplot2: Statistical Functions: stat_unique()", "What it computes") => {
            r#"stat_unique() removes every row that is an exact copy of an earlier row, looking only at the columns the layer uses.

What is left is drawn once."#
        }
        ("ggplot2: Statistical Functions: stat_unique()", "Main arguments") => {
            r#"It has no settings of its own.

Rows count as copies only when every column the layer uses is the same: x, y, and also colour or label if you mapped them."#
        }
        ("ggplot2: Statistical Functions: stat_unique()", "Using it") => {
            r#"Write it as stat = "unique" in a geom, such as geom_point() or geom_text().

It hides how many rows share a spot. If that count matters, use geom_count() instead."#
        }
        _ => return None,
    })
}
