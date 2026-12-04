---
title: "init(points:count:interiorPolygons:)"
path: /documentation/mapkit/mkpolygon/init(points:count:interiorpolygons:)
url: https://developer.apple.com/documentation/mapkit/mkpolygon/init(points:count:interiorpolygons:)
kind: init
module: MapKit
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 1.0+"
---

# init(points:count:interiorPolygons:)

*Initializer*

Creates and returns a polygon object from the specified set of map points and interior polygons.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 1.0+

```swift
convenience init(points: UnsafePointer<MKMapPoint>, count: Int, interiorPolygons: [MKPolygon]?)
```

## Parameters

- `points`: The array of map points defining the shape. The new object copy the data in this array.
- `count`: The number of items in the `points` array.
- `interiorPolygons`: An array of `MKPolygon` objects that define one or more cutout regions for the receiver’s polygon.

## Return Value

A new polygon object.

## See Also

### Creating a polygon overlay

- [`init(points:count:)`](init(points_count_)~dfdfb9.md) — Creates and returns a polygon object from the specified set of map points.
- [`init(coordinates:count:)`](init(coordinates_count_)~135d76.md) — Creates and returns a polygon object from the specified set of coordinates.
- [`init(coordinates:count:interiorPolygons:)`](init(coordinates_count_interiorpolygons_)~f4ebcd.md) — Creates and returns a polygon object from the specified set of coordinates and interior polygons.
