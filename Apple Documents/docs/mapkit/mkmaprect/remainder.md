---
title: "remainder"
path: /documentation/mapkit/mkmaprect/remainder
url: https://developer.apple.com/documentation/mapkit/mkmaprect/remainder
kind: property
module: MapKit
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 2.0+"
---

# remainder

*Instance Property*

A rectangle that represents the normalized portion of the specified rectangle that lies outside the world map boundaries.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 2.0+

```swift
var remainder: MKMapRect { get }
```

## Discussion

For a rectangle that lies on the 180th meridian, this function isolates the portion that lies outside the boundary, wraps it to the opposite side of the map, and returns that rectangle.

## See Also

### Comparing rectangles

- [`isNull`](isnull.md) — A Boolean value that indicates whether the specified rectangle is null.
- [`MKMapRectEqualToRect(_:_:)`](../mkmaprectequaltorect(____)~d86c22.md) — Returns a Boolean value that indicates whether two map rectangles are equal.
- [`isEmpty`](isempty.md) — A Boolean value that indicates whether the specified rectangle has no area.
- [`spans180thMeridian`](spans180thmeridian.md) — A Boolean value that indicates whether the specified map rectangle crosses the 180th meridian.
