# 000 - Use QtLocation + MapQuickItem instead of mapbox-gl-qml for map rendering

## Status

Accepted

## Context

RetroFIT needs to display maps for several use cases: viewing activity tracks with color-by-metadata, showing saved locations, and interactive point placement for creating new locations and courses.

The initial implementation used [mapbox-gl-qml](https://github.com/niccolov/mapbox-gl-qml), a QML plugin providing Mapbox GL Native rendering. It offers GPU-accelerated vector tile rendering with data-driven styling (e.g., coloring track segments by heart rate or speed via GL expressions).

However, RetroFIT targets distribution through the **Jolla Store** ("harbour"). Jolla Store policy requires that all RPM dependencies come from Jolla's official repositories. mapbox-gl-qml is only available in **Chum** (the community repository for Sailfish OS), not in Jolla's repos. Its RPM has `Vendor: chum`, which the Jolla Store rejects.

A workaround exists (rebuild in a personal OBS repo with Vendor unset), but this adds build infrastructure complexity and fragility — the package must be manually kept in sync with Chum updates.

## Decision

Abandon mapbox-gl-qml and use **QtLocation `Map` + `MapQuickItem`** for all map rendering.

The approach (known as the "Poor Maps pattern", proven in production by the [Poor Maps](https://github.com/otsaloma/poor-maps) Sailfish app for years):

- Use `QtLocation 5.0` `Map` component with the built-in HERE plugin as a canvas
- Fetch OSM raster tiles via QML `Image` element HTTP loading
- Display tiles as `MapQuickItem` overlays
- Render tracks as `MapQuickItem` with `Canvas` for polylines (split into short segments for color-by-metadata)
- Render markers as `MapQuickItem` with `Image`/`Rectangle`
- Tile coordinate math uses standard Web Mercator projection (pure JS, no external library)

The mapbox-gl-qml implementation was preserved as git tag `mapbox-gl-attempt` (commit `5f9438b`) for reference.

## Consequences

### Positive

- **Jolla Store compatible**: Zero external dependencies — uses only packages shipped with Sailfish OS
- **Proven approach**: Poor Maps has used this pattern successfully for years on Sailfish
- **Simpler build**: No need to manage Chum dependencies or personal OBS repos
- **Preserved option**: Tagged `mapbox-gl-attempt` allows revisiting if mapbox-gl-qml enters Jolla's repos or Chum becomes an accepted distribution channel

### Negative

- **Software-rendered tiles**: No GPU acceleration — tile rendering is slower, especially during pan/zoom with many overlays
- **Raster tiles only**: Loses vector tile advantages (crisp at any zoom, smaller downloads, dynamic styling)
- **Color-by-metadata complexity**: Mapbox GL expressions become Canvas-based polyline segment rendering — more code, potentially slower for long tracks
- **No built-in gesture handling for tile management**: Must implement tile fetching/caching logic that mapbox-gl-qml handled internally
