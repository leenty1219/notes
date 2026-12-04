---
title: "isNull"
path: /documentation/mapkit/mkmaprect/isnull
url: https://developer.apple.com/documentation/mapkit/mkmaprect/isnull
kind: property
module: MapKit
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# isNull

*Instance Property*

A Boolean value that indicates whether the specified rectangle is null.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
var isNull: Bool { get }
```

## Discussion

For this class, a rectangle is `null` if its origin point contains an invalid or infinite value.

## See Also

### Comparing rectangles

- [`MKMapRectEqualToRect(_:_:)`](../mkmaprectequaltorect(____)~d86c22.md) — Returns a Boolean value that indicates whether two map rectangles are equal.
- [`isEmpty`](isempty.md) — A Boolean value that indicates whether the specified rectangle has no area.
- [`spans180thMeridian`](spans180thmeridian.md) — A Boolean value that indicates whether the specified map rectangle crosses the 180th meridian.
- [`remainder`](remainder.md) — A rectangle that represents the normalized portion of the specified rectangle that lies outside the world map boundaries.
