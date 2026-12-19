library(ggplot2)
ggplot(mtcars, aes(x = wt, y = mpg)) +
  geom_point() +
  geom_hline(yintercept = 20, colour = "red") +
  geom_vline(xintercept = 3, linetype = "dashed") +
  geom_abline(intercept = 37.3, slope = -5.3, colour = "blue")
