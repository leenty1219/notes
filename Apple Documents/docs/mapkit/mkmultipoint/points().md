---
title: "points()"
path: /documentation/mapkit/mkmultipoint/points()
url: https://developer.apple.com/documentation/mapkit/mkmultipoint/points()
kind: method
module: MapKit
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 1.0+"
---

# points()

*Instance Method*

Returns an array of map points associated with the shape.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 1.0+

```swift
func points() -> UnsafeMutablePointer<MKMapPoint>
```

## Return Value

An unsafe mutable array of [`MKMapPoint`](../mkmappoint.md) structures.

## Discussion

The [`pointCount`](pointcount.md) property specifies the number of points in the array.

## See Also

### Related Documentation

- [Location and Maps Programming Guide](https://developer.apple.com/library/archive/documentation/UserExperience/Conceptual/LocationAwarenessPG/Introduction/Introduction.html#//apple_ref/doc/uid/TP40009497)

### Accessing the points in the shape

- [`pointCount`](pointcount.md) — The number of points associated with the shape.
- [`location(atPointIndex:)`](location(atpointindex_)~b6e486.md) — Translates a point index into a unit distance along the shape.
- [`locations(at:)`](locations(at_)~f661cf.md) — Translates a point index set into a unit distance along the shape.
