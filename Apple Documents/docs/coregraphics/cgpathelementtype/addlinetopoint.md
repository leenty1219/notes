---
title: "CGPathElementType.addLineToPoint"
path: /documentation/coregraphics/cgpathelementtype/addlinetopoint
url: https://developer.apple.com/documentation/coregraphics/cgpathelementtype/addlinetopoint
kind: case
module: Core Graphics
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CGPathElementType.addLineToPoint

*Case*

The path element that adds a line from the current point to a new point.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
case addLineToPoint
```

## Discussion

The element holds a single point for the destination. See the function [`CGPathAddLineToPoint`](../cgpathaddlinetopoint.md).

## See Also

### Constants

- [`CGPathElementType.moveToPoint`](movetopoint.md) — The path element that starts a new subpath.
- [`CGPathElementType.addQuadCurveToPoint`](addquadcurvetopoint.md) — The path element that adds a quadratic curve from the current point to the specified point.
- [`CGPathElementType.addCurveToPoint`](addcurvetopoint.md) — The path element that adds a cubic curve from the current point to the specified point.
- [`CGPathElementType.closeSubpath`](closesubpath.md) — The path element that closes and completes a subpath. The element does not contain any points. See the function [`closeSubpath()`](../cgmutablepath/closesubpath().md).
