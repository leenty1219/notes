---
title: "location(atPointIndex:)"
path: /documentation/mapkit/mkmultipoint/location(atpointindex:)
url: https://developer.apple.com/documentation/mapkit/mkmultipoint/location(atpointindex:)
kind: method
module: MapKit
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+, watchOS 7.0+"
---

# location(atPointIndex:)

*Instance Method*

Translates a point index into a unit distance along the shape.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+, watchOS 7.0+

```swift
func location(atPointIndex index: Int) -> CGFloat
```

## Parameters

- `index`: The index of the map point associated with the shape.

## Return Value

A [`CGFloat`](../../corefoundation/cgfloat-swift.struct.md) value that indicates the unit distance along the shape.

## See Also

### Accessing the points in the shape

- [`points()`](points().md) — Returns an array of map points associated with the shape.
- [`pointCount`](pointcount.md) — The number of points associated with the shape.
- [`locations(at:)`](locations(at_)~f661cf.md) — Translates a point index set into a unit distance along the shape.
