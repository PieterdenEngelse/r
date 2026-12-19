library(ggplot2)
temps <- data.frame(month = 1:12,
                    low  = c(-1, 0, 3, 6, 10, 13, 15, 15, 12, 8, 4, 1),
                    high = c(6, 7, 11, 15, 19, 22, 24, 24, 20, 15, 10, 7))
ggplot(temps, aes(x = month, ymin = low, ymax = high)) +
  geom_ribbon(fill = "skyblue")
