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
        _ => return None,
    })
}
