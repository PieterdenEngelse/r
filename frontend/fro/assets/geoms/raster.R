library(ggplot2)
ggplot(faithfuld, aes(x = waiting, y = eruptions, fill = density)) +
  geom_raster()
