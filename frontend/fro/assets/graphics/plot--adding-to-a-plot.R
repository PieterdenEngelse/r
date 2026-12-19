plot(mtcars$wt, mtcars$mpg)
abline(h = mean(mtcars$mpg), col = "red")
legend("topright", legend = "average", col = "red", lty = 1)
