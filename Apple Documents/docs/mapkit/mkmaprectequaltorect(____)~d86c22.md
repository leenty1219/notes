---
title: "MKMapRectEqualToRect(_:_:)"
path: /documentation/mapkit/mkmaprectequaltorect(_:_:)
url: https://developer.apple.com/documentation/mapkit/mkmaprectequaltorect(_:_:)
kind: func
module: MapKit
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# MKMapRectEqualToRect(_:_:)

*Function*

Returns a Boolean value that indicates whether two map rectangles are equal.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func MKMapRectEqualToRect(_ rect1: MKMapRect, _ rect2: MKMapRect) -> Bool
```

## Parameters

- `rect1`: The first map rectangle.
- `rect2`: The second map rectangle.

## Return Value

[`true`](../swift/true.md) if the rectangles are exactly the same, or [`false`](../swift/false.md) if the origin point or size values are different.

## See Also

### Comparing rectangles

- [`isNull`](mkmaprect/isnull.md) — A Boolean value that indicates whether the specified rectangle is null.
- [`isEmpty`](mkmaprect/isempty.md) — A Boolean value that indicates whether the specified rectangle has no area.
- [`spans180thMeridian`](mkmaprect/spans180thmeridian.md) — A Boolean value that indicates whether the specified map rectangle crosses the 180th meridian.
- [`remainder`](mkmaprect/remainder.md) — A rectangle that represents the normalized portion of the specified rectangle that lies outside the world map boundaries.
