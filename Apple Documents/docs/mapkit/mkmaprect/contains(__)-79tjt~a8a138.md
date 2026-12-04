---
title: "contains(_:)"
path: /documentation/mapkit/mkmaprect/contains(_:)-79tjt
url: https://developer.apple.com/documentation/mapkit/mkmaprect/contains(_:)-79tjt
kind: method
module: MapKit
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 2.0+"
---

# contains(_:)

*Instance Method*

Returns a Boolean value that indicates whether the specified map point lies within the rectangle.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 2.0+

```swift
func contains(_ point: MKMapPoint) -> Bool
```

## Parameters

- `point`: The point to check.

## Return Value

[`true`](../../swift/true.md) if the rectangle isn’t `null` or empty and the point is inside the rectangle; otherwise, [`false`](../../swift/false.md).

## Discussion

For this method, a point is inside the rectangle if its coordinates lie inside the rectangle or on the minimum X or minimum Y edge.

## See Also

### Intersecting the rectangle

- [`contains(_:)`](contains(__)-1z5oa~641652.md) — Returns a Boolean value that indicates whether one rectangle contains another.
- [`intersects(_:)`](intersects(__)~05159f.md) — Returns a Boolean value that indicates whether two rectangles intersect each other.
