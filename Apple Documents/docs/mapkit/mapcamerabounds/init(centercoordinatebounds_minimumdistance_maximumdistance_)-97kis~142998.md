---
title: "init(centerCoordinateBounds:minimumDistance:maximumDistance:)"
path: /documentation/mapkit/mapcamerabounds/init(centercoordinatebounds:minimumdistance:maximumdistance:)-97kis
url: https://developer.apple.com/documentation/mapkit/mapcamerabounds/init(centercoordinatebounds:minimumdistance:maximumdistance:)-97kis
kind: init
module: MapKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+"
---

# init(centerCoordinateBounds:minimumDistance:maximumDistance:)

*Initializer*

Creates a camera bounds with the specified region boundary and zoom ranges.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+

```swift
init(centerCoordinateBounds: MKCoordinateRegion, minimumDistance: Double? = nil, maximumDistance: Double? = nil)
```

## Parameters

- `centerCoordinateBounds`: A boundary of an area within which the map’s center needs to remain.
- `minimumDistance`: The minimum distance someone can zoom in on a map based on its center point, measured in meters.
- `maximumDistance`: The maximum distance someone can zoom out on a map based on its center point, measured in meters.

## See Also

### Creating a map camera bounds

- [`init(centerCoordinateBounds:minimumDistance:maximumDistance:)`](init(centercoordinatebounds_minimumdistance_maximumdistance_)-27z4p~81b82b.md) — Creates a camera bounds with the specified map rectangle boundary and zoom ranges.
- [`init(minimumDistance:maximumDistance:)`](init(minimumdistance_maximumdistance_)~003ce4.md) — Creates a camera bounds with the zoom ranges you specify.
