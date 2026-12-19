library(ggplot2)
ggplot(airquality, aes(x = Temp)) + stat_bin(bins = 15)
