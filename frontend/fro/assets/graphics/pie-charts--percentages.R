spend <- c(Rent = 40, Food = 25, Travel = 20, Other = 15)
pct <- round(100 * spend / sum(spend))
pie(spend, labels = paste0(names(spend), " ", pct, "%"))
