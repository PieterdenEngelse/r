library(ggplot2)
ggplot(mtcars, aes(x = wt, y = mpg)) +
  geom_point() +
  annotate("rect", xmin = 5.1, xmax = 5.6, ymin = 9.5, ymax = 15.5,
           fill = "red", alpha = 0.2) +
  annotate("text", x = 5.35, y = 17, label = "heaviest cars")
