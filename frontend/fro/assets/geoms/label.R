library(ggplot2)
cars <- head(mtcars, 8)
ggplot(cars, aes(x = wt, y = mpg, label = rownames(cars))) +
  geom_label() +
  scale_x_continuous(expand = expansion(mult = 0.2))
