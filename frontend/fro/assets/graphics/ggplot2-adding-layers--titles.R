library(ggplot2)
ggplot(mtcars, aes(x = wt, y = mpg, colour = factor(cyl))) +
  geom_point() +
  labs(title = "Heavier cars go fewer miles",
       x = "Weight (1000 lb)", y = "Miles per gallon",
       colour = "Cylinders")
