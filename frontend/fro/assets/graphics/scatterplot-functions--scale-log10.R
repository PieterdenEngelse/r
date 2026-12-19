library(ggplot2)
ggplot(diamonds, aes(x = carat, y = price)) +
  geom_point(alpha = 0.05) +
  scale_x_log10() +
  scale_y_log10()
