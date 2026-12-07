---
title: "CGSizeEqualToSize"
path: /documentation/coregraphics/cgsizeequaltosize-c.macro
url: https://developer.apple.com/documentation/coregraphics/cgsizeequaltosize-c.macro
kind: macro
module: Core Graphics
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CGSizeEqualToSize

*Macro*

Returns whether two sizes are equal.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```occ
#define CGSizeEqualToSize
```

## Parameters

- `size1`: The first size to examine.
- `size2`: The second size to examine.

## Return Value

[`true`](../swift/true.md) if the two specified sizes are equal; otherwise, [`false`](../swift/false.md).

## See Also

### Comparing Values

- [`CGPointEqualToPoint`](cgpointequaltopoint-c.macro.md) — Returns whether two points are equal.
- [`CGRectEqualToRect(_:_:)`](cgrectequaltorect(____)~dea8f5.md) — Returns whether two rectangles are equal in size and position. *(deprecated)*
- [`CGRectIntersectsRect(_:_:)`](cgrectintersectsrect(____)~6c1d09.md) — Returns whether two rectangles intersect.
