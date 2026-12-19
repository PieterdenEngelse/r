library(ggplot2)
ggplot(mtcars, aes(x = factor(cyl), y = mpg)) + stat_ydensity()
