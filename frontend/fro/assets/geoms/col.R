library(ggplot2)
sales <- data.frame(day = c("Mon", "Tue", "Wed"), amount = c(12, 18, 9))
ggplot(sales, aes(x = day, y = amount)) +
  geom_col()
