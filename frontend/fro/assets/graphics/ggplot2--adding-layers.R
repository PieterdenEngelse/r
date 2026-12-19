library(ggplot2)
ggplot(mtcars, aes(x = wt, y = mpg)) +
  geom_point(colour = "blue") +
  labs(title = "Weight and miles, by cylinders",
       x = "Weight", y = "Miles per gallon") +
  facet_wrap(~ cyl)
