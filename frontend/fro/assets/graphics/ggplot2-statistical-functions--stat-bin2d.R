library(ggplot2)
install.packages("hexbin")   # once, for stat_binhex()
ggplot(diamonds, aes(x = carat, y = price)) + stat_bin2d(bins = 30)
ggplot(diamonds, aes(x = carat, y = price)) + stat_binhex(bins = 30)
