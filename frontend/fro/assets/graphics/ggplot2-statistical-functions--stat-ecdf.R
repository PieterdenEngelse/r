library(ggplot2)
ggplot(mtcars, aes(x = mpg)) + stat_ecdf()
