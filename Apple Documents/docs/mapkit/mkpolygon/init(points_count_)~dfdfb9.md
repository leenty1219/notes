---
title: "init(points:count:)"
path: /documentation/mapkit/mkpolygon/init(points:count:)
url: https://developer.apple.com/documentation/mapkit/mkpolygon/init(points:count:)
kind: init
module: MapKit
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 1.0+"
---

# init(points:count:)

*Initializer*

Creates and returns a polygon object from the specified set of map points.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 1.0+

```swift
convenience init(points: UnsafePointer<MKMapPoint>, count: Int)
```

## Parameters

- `points`: The array of map points defining the shape. The new object copy the data in this array.
- `count`: The number of items in the `points` array.

## Return Value

A new polygon object.

## See Also

### Related Documentation

- [Location and Maps Programming Guide](https://developer.apple.com/library/archive/documentation/UserExperience/Conceptual/LocationAwarenessPG/Introduction/Introduction.html#//apple_ref/doc/uid/TP40009497)

### Creating a polygon overlay

- [`init(points:count:interiorPolygons:)`](init(points_count_interiorpolygons_)~54ad62.md) — Creates and returns a polygon object from the specified set of map points and interior polygons.
- [`init(coordinates:count:)`](init(coordinates_count_)~135d76.md) — Creates and returns a polygon object from the specified set of coordinates.
- [`init(coordinates:count:interiorPolygons:)`](init(coordinates_count_interiorpolygons_)~f4ebcd.md) — Creates and returns a polygon object from the specified set of coordinates and interior polygons.
