library(ggplot2)
ggplot(mtcars, aes(sample = mpg)) +
  stat_qq() +
  stat_qq_line(colour = "red")
