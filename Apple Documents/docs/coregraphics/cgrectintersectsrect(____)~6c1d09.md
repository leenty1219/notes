---
title: "CGRectIntersectsRect(_:_:)"
path: /documentation/coregraphics/cgrectintersectsrect(_:_:)
url: https://developer.apple.com/documentation/coregraphics/cgrectintersectsrect(_:_:)
kind: func
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# CGRectIntersectsRect(_:_:)

*Function*

Returns whether two rectangles intersect.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func CGRectIntersectsRect(_ rect1: CGRect, _ rect2: CGRect) -> Bool
```

## Parameters

- `rect1`: The first rectangle to examine.
- `rect2`: The second rectangle to examine.

## Return Value

[`true`](../swift/true.md) if the two specified rectangles intersect; otherwise, [`false`](../swift/false.md). The first rectangle intersects the second if the intersection of the rectangles is not equal to the null rectangle.

## See Also

### Comparing Values

- [`CGRectEqualToRect(_:_:)`](cgrectequaltorect(____)~dea8f5.md) — Returns whether two rectangles are equal in size and position. *(deprecated)*
