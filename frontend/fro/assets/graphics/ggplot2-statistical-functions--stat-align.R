library(ggplot2)
two <- data.frame(
  x = c(1, 3, 5, 2, 4, 6),
  y = c(1, 3, 2, 2, 1, 3),
  shop = rep(c("A", "B"), each = 3)
)
ggplot(two, aes(x = x, y = y, fill = shop)) +
  geom_area(stat = "align")
