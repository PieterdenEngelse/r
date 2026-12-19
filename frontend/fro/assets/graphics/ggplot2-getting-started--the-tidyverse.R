install.packages("tidyverse")   # once
library(tidyverse)
ggplot(mpg, aes(x = class)) + geom_bar()
