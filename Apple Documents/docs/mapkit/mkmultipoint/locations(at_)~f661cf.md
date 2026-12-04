---
title: "locations(at:)"
path: /documentation/mapkit/mkmultipoint/locations(at:)
url: https://developer.apple.com/documentation/mapkit/mkmultipoint/locations(at:)
kind: method
module: MapKit
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS, watchOS 7.0+"
---

# locations(at:)

*Instance Method*

Translates a point index set into a unit distance along the shape.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS, watchOS 7.0+

```swift
func locations(at indexes: IndexSet) -> [CGFloat]
```

## Parameters

- `indexes`: The index set of map points associated with the shape.

## Return Value

An array of [`CGFloat`](../../corefoundation/cgfloat-swift.struct.md) values.

## See Also

### Accessing the points in the shape

- [`points()`](points().md) — Returns an array of map points associated with the shape.
- [`pointCount`](pointcount.md) — The number of points associated with the shape.
- [`location(atPointIndex:)`](location(atpointindex_)~b6e486.md) — Translates a point index into a unit distance along the shape.
