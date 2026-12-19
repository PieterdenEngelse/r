library(ggplot2)
sales <- data.frame(month = 1:6, amount = c(3, 5, 4, 7, 6, 8))
ggplot(sales, aes(x = month, y = amount)) +
  geom_point() +
  stat_connect(connection = "hv")
