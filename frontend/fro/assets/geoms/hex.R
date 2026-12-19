library(ggplot2)
ggplot(diamonds, aes(x = carat, y = price)) +
  geom_hex(bins = 30)
