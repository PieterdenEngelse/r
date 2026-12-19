library(ggplot2)
middle <- function(df) {
  data.frame(x = mean(df$x), y = mean(df$y))
}
ggplot(mtcars, aes(x = wt, y = mpg, colour = factor(cyl))) +
  geom_point() +
  stat_manual(fun = middle, size = 6, shape = 4)
