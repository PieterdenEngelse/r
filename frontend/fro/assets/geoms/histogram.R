library(ggplot2)
ggplot(faithful, aes(x = waiting)) +
  geom_histogram(bins = 20)
