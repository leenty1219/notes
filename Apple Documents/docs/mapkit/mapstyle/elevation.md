---
title: "MapStyle.Elevation"
path: /documentation/mapkit/mapstyle/elevation
url: https://developer.apple.com/documentation/mapkit/mapstyle/elevation
kind: struct
module: MapKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+"
---

# MapStyle.Elevation

*Structure*

Values you use to determine whether a map renders elevation.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+

```swift
struct Elevation
```

## Topics

### Elevation styles

- [`automatic`](elevation/automatic.md) — The default elevation style, that renders a flat, 2D map.
- [`flat`](elevation/flat.md) — A value that renders a flat, 2D map.
- [`realistic`](elevation/realistic.md) — A value that renders a realistic, 3D map.

## See Also

### Creating map styles

- [`hybrid(elevation:pointsOfInterest:showsTraffic:)`](hybrid(elevation_pointsofinterest_showstraffic_)~89bade.md) — Creates a hybrid map style that includes the elevation, point of interest, and traffic characteristics you specify.
- [`imagery(elevation:)`](imagery(elevation_)~6d8482.md) — Creates a map style based on satellite imagery with the elevation characteristics you specify.
- [`standard(elevation:emphasis:pointsOfInterest:showsTraffic:)`](standard(elevation_emphasis_pointsofinterest_showstraffic_)~2ba0f7.md) — Creates a standard map style that includes the elevation, point of interest, and traffic characteristics you specify.
- [`MapStyle.StandardEmphasis`](standardemphasis.md) — Values that control how the framework emphasizes map features.
