---
title: "init(coordinates:count:)"
path: /documentation/mapkit/mkpolyline/init(coordinates:count:)
url: https://developer.apple.com/documentation/mapkit/mkpolyline/init(coordinates:count:)
kind: init
module: MapKit
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 1.0+"
---

# init(coordinates:count:)

*Initializer*

Creates a polyline object from the specified set of coordinates.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 1.0+

```swift
convenience init(coordinates coords: UnsafePointer<CLLocationCoordinate2D>, count: Int)
```

## Parameters

- `coords`: The array of coordinates defining the shape. The initializer copies the data in this array to the new object.
- `count`: The number of items in the `coords` array.

## Return Value

A new polyline object.

## See Also

### Creating a polyline overlay

- [`init(points:count:)`](init(points_count_)~dfdfb9.md) — Creates a polyline object from the specified set of map points.
