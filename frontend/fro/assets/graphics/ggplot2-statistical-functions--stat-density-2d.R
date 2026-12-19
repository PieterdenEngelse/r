library(ggplot2)
ggplot(faithful, aes(x = waiting, y = eruptions)) +
  geom_point(colour = "grey") +
  stat_density_2d()
