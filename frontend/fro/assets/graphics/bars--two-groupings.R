counts <- table(mtcars$am, mtcars$cyl)
barplot(counts, beside = TRUE, xlab = "Cylinders",
        legend.text = c("automatic", "manual"),
        args.legend = list(x = "topleft"))
