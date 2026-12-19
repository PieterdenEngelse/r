library(ggplot2)
ggplot(faithfuld, aes(x = waiting, y = eruptions, z = density)) +
  stat_contour_filled()
