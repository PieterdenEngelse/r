library(ggplot2)
ggplot(faithful, aes(x = waiting, y = eruptions)) +
  stat_density_2d_filled()
