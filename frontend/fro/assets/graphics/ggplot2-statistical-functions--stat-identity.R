library(ggplot2)
scores <- data.frame(name = c("Ann", "Bob", "Cem"),
                     points = c(12, 18, 9))
ggplot(scores, aes(x = name, y = points)) + stat_identity(geom = "col")
