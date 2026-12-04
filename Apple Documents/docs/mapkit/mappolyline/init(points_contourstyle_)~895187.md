---
title: "init(points:contourStyle:)"
path: /documentation/mapkit/mappolyline/init(points:contourstyle:)
url: https://developer.apple.com/documentation/mapkit/mappolyline/init(points:contourstyle:)
kind: init
module: MapKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+"
---

# init(points:contourStyle:)

*Initializer*

Creates a new polyline that traces a path between the provided points using the specifed contour style.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+

```swift
init(points: [MKMapPoint], contourStyle: MapPolyline.ContourStyle = .straight)
```

## Parameters

- `points`: The points to trace the path between.
- `contourStyle`: The [`MapPolyline.ContourStyle`](contourstyle.md) to use.

## See Also

### Creating a polyline

- [`init(_:)`](init(__)-93u7w~1615fe.md) — Creates a polyline from polyline you provide.
- [`init(_:)`](init(__)-5p2kx~7826be.md) — Creates a polyline that traces the route you provide.
- [`init(coordinates:contourStyle:)`](init(coordinates_contourstyle_)~30c4f6.md) — Creates a polyline that traces a path between the given coordinates using the specifed contour style.
