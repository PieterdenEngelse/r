library(ggplot2)
set.seed(1)
ggplot(mpg, aes(x = cyl, y = hwy)) +
  geom_point(position = "jitter")
