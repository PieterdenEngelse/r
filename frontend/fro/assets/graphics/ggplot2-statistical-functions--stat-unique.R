library(ggplot2)
ggplot(mpg, aes(x = cyl, y = hwy)) +
  geom_point(stat = "unique", alpha = 0.3, size = 3)
