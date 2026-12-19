library(ggplot2)
ggplot(mtcars, aes(x = wt, y = mpg)) +
  geom_point() +
  theme(axis.title = element_text(colour = "blue", size = 16),
        axis.line = element_line(colour = "black"),
        panel.background = element_rect(fill = "lightyellow"),
        panel.grid = element_blank())
