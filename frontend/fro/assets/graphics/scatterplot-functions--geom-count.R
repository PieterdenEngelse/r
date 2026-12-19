library(ggplot2)
ggplot(mpg, aes(x = cty, y = hwy)) +
  geom_count()
