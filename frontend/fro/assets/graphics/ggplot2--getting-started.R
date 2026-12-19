install.packages("ggplot2")   # once
library(ggplot2)              # in every session
ggplot(mtcars, aes(x = mpg)) + geom_histogram(bins = 10)
