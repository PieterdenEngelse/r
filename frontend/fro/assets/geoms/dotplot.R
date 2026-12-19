library(ggplot2)
ggplot(mtcars, aes(x = mpg)) +
  geom_dotplot(binwidth = 1.5)
