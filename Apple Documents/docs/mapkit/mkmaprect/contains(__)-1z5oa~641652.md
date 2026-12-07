---
title: "contains(_:)"
path: /documentation/mapkit/mkmaprect/contains(_:)-1z5oa
url: https://developer.apple.com/documentation/mapkit/mkmaprect/contains(_:)-1z5oa
kind: method
module: MapKit
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 2.0+"
---

# contains(_:)

*Instance Method*

Returns a Boolean value that indicates whether one rectangle contains another.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 2.0+

```swift
func contains(_ rect2: MKMapRect) -> Bool
```

## Parameters

- `rect2`: The rectangle that `rect1` might contain.

## Return Value

[`true`](../../swift/true.md) if `rect2` is `null` or lies entirely inside `rect1`; otherwise, returns [`false`](../../swift/false.md) if `rect1` is `null` or doesn’t completely enclose `rect2`.

## See Also

### Intersecting the rectangle

- [`contains(_:)`](contains(__)-79tjt~a8a138.md) — Returns a Boolean value that indicates whether the specified map point lies within the rectangle.
- [`intersects(_:)`](intersects(__)~05159f.md) — Returns a Boolean value that indicates whether two rectangles intersect each other.
