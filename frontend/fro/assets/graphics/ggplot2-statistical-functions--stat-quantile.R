library(ggplot2)
install.packages("quantreg")   # once
ggplot(mtcars, aes(x = wt, y = mpg)) +
  geom_point() +
  stat_quantile(quantiles = c(0.25, 0.5, 0.75), formula = y ~ x)
