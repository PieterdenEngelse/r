library(ggplot2)
ggplot(mtcars, aes(x = wt, y = mpg)) +
  geom_point() +
  ggtitle("Heavier cars go fewer miles") +
  xlab("Weight (1000 lb)") +
  ylab("Miles per gallon")
