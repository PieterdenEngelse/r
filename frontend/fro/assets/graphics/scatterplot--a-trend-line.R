plot(mtcars$wt, mtcars$mpg)
abline(lm(mpg ~ wt, data = mtcars), col = "red")
