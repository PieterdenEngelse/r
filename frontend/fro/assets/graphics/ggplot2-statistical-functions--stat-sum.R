library(ggplot2)
ggplot(mpg, aes(x = cyl, y = hwy)) + stat_sum()
