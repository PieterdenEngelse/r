shop_a <- c(12, 15, 14, 18, 21, 19)
shop_b <- c(10, 11, 15, 16, 15, 20)
plot(shop_a, type = "l", col = "blue", ylim = c(5, 25))
lines(shop_b, col = "red")
legend("topleft", legend = c("Shop A", "Shop B"),
       col = c("blue", "red"), lty = 1)
