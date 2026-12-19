library(ggplot2)
set.seed(1)
ggplot(mpg, aes(x = cyl, y = hwy)) +
  geom_jitter(width = 0.2, height = 0)
