library(ggplot2)
walk <- data.frame(x = c(1, 3, 2, 4, 3), y = c(1, 2, 4, 3, 5))
ggplot(walk, aes(x = x, y = y)) +
  geom_path() +
  geom_point()
