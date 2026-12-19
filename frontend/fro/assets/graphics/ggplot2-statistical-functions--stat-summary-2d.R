library(ggplot2)
ggplot(diamonds, aes(x = carat, y = depth, z = price)) +
  stat_summary_2d(fun = mean)
