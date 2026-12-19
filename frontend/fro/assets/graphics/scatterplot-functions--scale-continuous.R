library(ggplot2)
ggplot(mtcars, aes(x = wt, y = mpg)) +
  geom_point() +
  scale_x_continuous(name = "Weight (1000 lb)", breaks = 1:6) +
  scale_y_continuous(name = "Miles per gallon", limits = c(0, 40))
