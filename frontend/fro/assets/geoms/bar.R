library(ggplot2)
ggplot(mtcars, aes(x = factor(cyl))) +
  geom_bar()
