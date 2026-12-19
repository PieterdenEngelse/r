library(ggplot2)
results <- data.frame(group = c("A", "B", "C"), mean = c(10, 14, 12),
                      low = c(8, 11, 9), high = c(12, 17, 15))
ggplot(results, aes(x = group, ymin = low, ymax = high)) +
  geom_linerange()
