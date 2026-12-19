library(ggplot2)
ggplot() +
  geom_segment(aes(x = 1, y = 1, xend = 4, yend = 3)) +
  xlim(0, 5) +
  ylim(0, 4)
