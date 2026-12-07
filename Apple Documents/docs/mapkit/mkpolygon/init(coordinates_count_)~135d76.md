---
title: "init(coordinates:count:)"
path: /documentation/mapkit/mkpolygon/init(coordinates:count:)
url: https://developer.apple.com/documentation/mapkit/mkpolygon/init(coordinates:count:)
kind: init
module: MapKit
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 1.0+"
---

# init(coordinates:count:)

*Initializer*

Creates and returns a polygon object from the specified set of coordinates.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 1.0+

```swift
convenience init(coordinates coords: UnsafePointer<CLLocationCoordinate2D>, count: Int)
```

## Parameters

- `coords`: The array of coordinates defining the shape. The new object copies the data in this array.
- `count`: The number of items in the `coords` array.

## Return Value

A new polygon object.

## See Also

### Creating a polygon overlay

- [`init(points:count:)`](init(points_count_)~dfdfb9.md) — Creates and returns a polygon object from the specified set of map points.
- [`init(points:count:interiorPolygons:)`](init(points_count_interiorpolygons_)~54ad62.md) — Creates and returns a polygon object from the specified set of map points and interior polygons.
- [`init(coordinates:count:interiorPolygons:)`](init(coordinates_count_interiorpolygons_)~f4ebcd.md) — Creates and returns a polygon object from the specified set of coordinates and interior polygons.
