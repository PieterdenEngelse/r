library(ggplot2)
ggplot(faithful, aes(x = eruptions, y = waiting)) +
  geom_point() +
  geom_density_2d()
