library(ggplot2)
ggplot(diamonds, aes(x = carat, y = price)) +
  geom_bin2d(bins = 40)
