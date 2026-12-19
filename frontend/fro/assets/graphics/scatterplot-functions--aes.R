library(ggplot2)
ggplot(mtcars, aes(x = wt, y = mpg, colour = hp)) +
  geom_point(size = 3)
