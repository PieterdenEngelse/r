library(ggplot2)
ggplot(mtcars, aes(x = wt, y = mpg)) +
  geom_point() +
  geom_abline(slope = -5, intercept = 37, colour = "blue")
