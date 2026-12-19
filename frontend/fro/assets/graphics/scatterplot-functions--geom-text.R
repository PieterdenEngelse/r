library(ggplot2)
few <- mtcars[1:8, ]
few$name <- rownames(few)
ggplot(few, aes(x = wt, y = mpg, label = name)) +
  geom_point() +
  geom_label(nudge_y = 0.5)
