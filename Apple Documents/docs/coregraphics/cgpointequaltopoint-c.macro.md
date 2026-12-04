---
title: "CGPointEqualToPoint"
path: /documentation/coregraphics/cgpointequaltopoint-c.macro
url: https://developer.apple.com/documentation/coregraphics/cgpointequaltopoint-c.macro
kind: macro
module: Core Graphics
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CGPointEqualToPoint

*Macro*

Returns whether two points are equal.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```occ
#define CGPointEqualToPoint
```

## Parameters

- `point1`: The first point to examine.
- `point2`: The second point to examine.

## Return Value

[`true`](../swift/true.md) if the two specified points are the same; otherwise, [`false`](../swift/false.md).

## See Also

### Comparing Values

- [`CGSizeEqualToSize`](cgsizeequaltosize-c.macro.md) — Returns whether two sizes are equal.
- [`CGRectEqualToRect(_:_:)`](cgrectequaltorect(____)~dea8f5.md) — Returns whether two rectangles are equal in size and position. *(deprecated)*
- [`CGRectIntersectsRect(_:_:)`](cgrectintersectsrect(____)~6c1d09.md) — Returns whether two rectangles intersect.
