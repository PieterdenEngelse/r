plot(iris$Petal.Length, iris$Petal.Width, col = iris$Species, pch = 19)
legend("topleft", legend = levels(iris$Species), col = 1:3, pch = 19)
