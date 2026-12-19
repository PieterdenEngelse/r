library(ggplot2)
ggplot(airquality, aes(x = Temp)) + stat_density()
