library(ggplot2)
library(sf)
nc <- st_read(system.file("shape/nc.shp", package = "sf"), quiet = TRUE)
nc <- st_transform(nc, 32119)
ggplot(nc) +
  geom_sf() +
  stat_sf_coordinates(colour = "red")
