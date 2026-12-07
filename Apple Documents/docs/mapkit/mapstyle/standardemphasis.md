---
title: "MapStyle.StandardEmphasis"
path: /documentation/mapkit/mapstyle/standardemphasis
url: https://developer.apple.com/documentation/mapkit/mapstyle/standardemphasis
kind: struct
module: MapKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+"
---

# MapStyle.StandardEmphasis

*Structure*

Values that control how the framework emphasizes map features.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+

```swift
struct StandardEmphasis
```

## Topics

### Controlling the map’s emphasis

- [`automatic`](standardemphasis/automatic.md) — The default level of emphasis.
- [`muted`](standardemphasis/muted.md) — A muted emphasis style, that deemphasizes the map’s imagery.

## See Also

### Creating map styles

- [`hybrid(elevation:pointsOfInterest:showsTraffic:)`](hybrid(elevation_pointsofinterest_showstraffic_)~89bade.md) — Creates a hybrid map style that includes the elevation, point of interest, and traffic characteristics you specify.
- [`imagery(elevation:)`](imagery(elevation_)~6d8482.md) — Creates a map style based on satellite imagery with the elevation characteristics you specify.
- [`standard(elevation:emphasis:pointsOfInterest:showsTraffic:)`](standard(elevation_emphasis_pointsofinterest_showstraffic_)~2ba0f7.md) — Creates a standard map style that includes the elevation, point of interest, and traffic characteristics you specify.
- [`MapStyle.Elevation`](elevation.md) — Values you use to determine whether a map renders elevation.
