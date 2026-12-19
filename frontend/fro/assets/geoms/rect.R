library(ggplot2)
ggplot(economics, aes(x = date, y = unemploy)) +
  geom_rect(aes(xmin = as.Date("2008-01-01"), xmax = as.Date("2009-06-30"),
                ymin = -Inf, ymax = Inf), fill = "grey85") +
  geom_line()
