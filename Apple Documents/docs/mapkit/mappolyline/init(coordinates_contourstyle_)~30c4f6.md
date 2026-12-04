---
title: "init(coordinates:contourStyle:)"
path: /documentation/mapkit/mappolyline/init(coordinates:contourstyle:)
url: https://developer.apple.com/documentation/mapkit/mappolyline/init(coordinates:contourstyle:)
kind: init
module: MapKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+"
---

# init(coordinates:contourStyle:)

*Initializer*

Creates a polyline that traces a path between the given coordinates using the specifed contour style.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+

```swift
init(coordinates: [CLLocationCoordinate2D], contourStyle: MapPolyline.ContourStyle = .straight)
```

## Parameters

- `coordinates`: The coordinates to trace the path between.
- `contourStyle`: The [`MapPolyline.ContourStyle`](contourstyle.md) to use.

## See Also

### Creating a polyline

- [`init(_:)`](init(__)-93u7w~1615fe.md) — Creates a polyline from polyline you provide.
- [`init(_:)`](init(__)-5p2kx~7826be.md) — Creates a polyline that traces the route you provide.
- [`init(points:contourStyle:)`](init(points_contourstyle_)~895187.md) — Creates a new polyline that traces a path between the provided points using the specifed contour style.
