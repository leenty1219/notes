---
title: "locationsAtPointIndexes:"
path: /documentation/mapkit/mkmultipoint/locationsatpointindexes:
url: https://developer.apple.com/documentation/mapkit/mkmultipoint/locationsatpointindexes:
kind: method
module: MapKit
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+, watchOS 7.0+"
---

# locationsAtPointIndexes:

*Instance Method*

Returns a set of unit distance values that correspond to the point indexes along the shape.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+, watchOS 7.0+

```occ
- (NSArray<NSNumber *> *) locationsAtPointIndexes:(NSIndexSet *) indexes;
```

## Parameters

- `indexes`: A set of map point indexes associated with the shape.

## Return Value

An [`NSIndexSet`](../../foundation/nsindexset.md) that corresponds to the point indexes along the shape.

## See Also

### Accessing the points in the shape

- [`points()`](points().md) — Returns an array of map points associated with the shape.
- [`pointCount`](pointcount.md) — The number of points associated with the shape.
- [`location(atPointIndex:)`](location(atpointindex_)~b6e486.md) — Translates a point index into a unit distance along the shape.
