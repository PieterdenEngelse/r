library(ggplot2)
sales <- data.frame(day = 1:8, total = c(2, 2, 5, 6, 6, 10, 12, 13))
ggplot(sales, aes(x = day, y = total)) +
  geom_step()
