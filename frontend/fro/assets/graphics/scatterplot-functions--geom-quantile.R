library(ggplot2)
install.packages("quantreg")   # once
ggplot(mtcars, aes(x = wt, y = mpg)) +
  geom_point() +
  geom_quantile(quantiles = c(0.1, 0.5, 0.9), formula = y ~ x)
