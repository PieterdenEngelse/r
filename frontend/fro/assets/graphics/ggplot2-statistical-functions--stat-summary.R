library(ggplot2)
ggplot(mtcars, aes(x = factor(cyl), y = mpg)) +
  geom_point(colour = "grey") +
  stat_summary(fun = mean, geom = "point", colour = "red", size = 4)
