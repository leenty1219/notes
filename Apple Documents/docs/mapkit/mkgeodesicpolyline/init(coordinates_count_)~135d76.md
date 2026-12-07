---
title: "init(coordinates:count:)"
path: /documentation/mapkit/mkgeodesicpolyline/init(coordinates:count:)
url: https://developer.apple.com/documentation/mapkit/mkgeodesicpolyline/init(coordinates:count:)
kind: init
module: MapKit
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 1.0+"
---

# init(coordinates:count:)

*Initializer*

Creates and returns a geodesic polyline using the specified coordinates.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 1.0+

```swift
convenience init(coordinates coords: UnsafePointer<CLLocationCoordinate2D>, count: Int)
```

## Parameters

- `coords`: A pointer to the array of coordinates that define the path.
- `count`: The number of items in the `coords` array.

## Return Value

A new geodesic polyline object.

## See Also

### Creating a geodesic polyline overlay

- [`init(points:count:)`](init(points_count_)~dfdfb9.md) — Creates and returns a geodesic polyline using the specified map points.
