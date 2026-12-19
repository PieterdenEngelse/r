library(ggplot2)
arrow_to <- data.frame(x = 4.2, y = 28, xend = 5.3, yend = 15.5)
ggplot(mtcars, aes(x = wt, y = mpg)) +
  geom_point() +
  geom_segment(data = arrow_to, aes(x = x, y = y, xend = xend, yend = yend),
               colour = "red") +
  geom_curve(data = arrow_to, aes(x = x, y = y, xend = xend, yend = yend),
             colour = "blue", curvature = 0.3)
