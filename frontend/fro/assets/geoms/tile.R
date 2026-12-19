library(ggplot2)
grid <- expand.grid(x = 1:5, y = 1:5)
grid$value <- grid$x * grid$y
ggplot(grid, aes(x = x, y = y, fill = value)) +
  geom_tile()
