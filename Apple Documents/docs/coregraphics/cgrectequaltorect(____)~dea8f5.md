---
title: "CGRectEqualToRect(_:_:)"
path: /documentation/coregraphics/cgrectequaltorect(_:_:)
url: https://developer.apple.com/documentation/coregraphics/cgrectequaltorect(_:_:)
kind: func
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# CGRectEqualToRect(_:_:)

*Function*

Returns whether two rectangles are equal in size and position.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func CGRectEqualToRect(_ rect1: CGRect, _ rect2: CGRect) -> Bool
```

## Parameters

- `rect1`: The first rectangle to examine.
- `rect2`: The second rectangle to examine.

## Return Value

[`true`](../swift/true.md) if the two specified rectangles have equal size and origin values, or if both rectangles are null rectangles. Otherwise, [`false`](../swift/false.md).

## See Also

### Comparing Values

- [`CGRectIntersectsRect(_:_:)`](cgrectintersectsrect(____)~6c1d09.md) — Returns whether two rectangles intersect.
