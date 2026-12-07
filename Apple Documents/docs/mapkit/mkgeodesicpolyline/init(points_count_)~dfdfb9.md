---
title: "init(points:count:)"
path: /documentation/mapkit/mkgeodesicpolyline/init(points:count:)
url: https://developer.apple.com/documentation/mapkit/mkgeodesicpolyline/init(points:count:)
kind: init
module: MapKit
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 1.0+"
---

# init(points:count:)

*Initializer*

Creates and returns a geodesic polyline using the specified map points.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 1.0+

```swift
convenience init(points: UnsafePointer<MKMapPoint>, count: Int)
```

## Parameters

- `points`: A pointer to the array of map points that define the path.
- `count`: The number of items in the `points` array.

## Return Value

A new geodesic polyline object.

## See Also

### Creating a geodesic polyline overlay

- [`init(coordinates:count:)`](init(coordinates_count_)~135d76.md) — Creates and returns a geodesic polyline using the specified coordinates.
