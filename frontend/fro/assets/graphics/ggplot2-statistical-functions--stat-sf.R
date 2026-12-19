library(ggplot2)
library(sf)
nc <- st_read(system.file("shape/nc.shp", package = "sf"), quiet = TRUE)
ggplot(nc) +
  stat_sf(aes(fill = AREA), geom = "sf") +
  coord_sf()
