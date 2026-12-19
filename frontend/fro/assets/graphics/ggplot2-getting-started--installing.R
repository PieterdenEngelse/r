install.packages("ggplot2")   # once
library(ggplot2)
ggplot(mtcars, aes(x = wt, y = mpg)) + geom_point()
