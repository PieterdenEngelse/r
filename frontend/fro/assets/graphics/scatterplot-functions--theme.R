library(ggplot2)
ggplot(mtcars, aes(x = wt, y = mpg)) +
  geom_point() +
  ggtitle("Weight and miles") +
  theme(plot.title = element_text(size = 20, face = "bold"),
        panel.background = element_rect(fill = "white"),
        panel.grid.major = element_line(colour = "grey85"))
