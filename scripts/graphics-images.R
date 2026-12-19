# Draws the picture for every Graphics example: each
# frontend/fro/assets/graphics/<name>.R becomes <name>.png beside it.
# Runs the code as the Console would (a visible value is printed, so a
# ggplot draws), skipping install.packages() lines. Fails if an example
# prints anything, warns or gives a message (a package's own greeting
# when loaded is allowed): the page shows only the
# code and the picture. Run by `just graphics-images`.
dir <- normalizePath("frontend/fro/assets/graphics")
# Run where a file an example saves (ggsave) does no harm.
setwd(tempdir())
bad <- character()
for (f in list.files(dir, pattern = "\\.R$", full.names = TRUE)) {
  lines <- readLines(f)
  lines <- lines[!grepl("install.packages", lines, fixed = TRUE)]
  out <- sub("\\.R$", ".png", f)
  png(out, width = 900, height = 600, res = 120, type = "cairo")
  said <- character()
  env <- new.env(parent = globalenv())
  printed <- withCallingHandlers(
    capture.output(for (e in parse(text = lines)) {
      v <- withVisible(eval(e, env))
      if (v$visible) print(v$value)
    }),
    warning = function(w) { said <<- c(said, conditionMessage(w)); invokeRestart("muffleWarning") },
    packageStartupMessage = function(m) invokeRestart("muffleMessage"),
    message = function(m) { said <<- c(said, conditionMessage(m)); invokeRestart("muffleMessage") }
  )
  dev.off()
  if (length(printed) || length(said)) {
    bad <- c(bad, f)
    cat(basename(f), ":\n", paste(c(printed, said), collapse = "\n"), "\n")
  }
}
if (length(bad)) stop("these examples print, warn or say something: ", paste(basename(bad), collapse = ", "))
cat("drew", length(list.files(dir, pattern = "\\.png$")), "pictures\n")
