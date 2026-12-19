library(ggplot2)
ggplot(mpg, aes(x = displ, y = hwy)) +
  geom_point(colour = "grey") +
  stat_summary_bin(fun = mean, geom = "col", bins = 8, alpha = 0.5)
