---
title: "CGPathElementType.addCurveToPoint"
path: /documentation/coregraphics/cgpathelementtype/addcurvetopoint
url: https://developer.apple.com/documentation/coregraphics/cgpathelementtype/addcurvetopoint
kind: case
module: Core Graphics
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CGPathElementType.addCurveToPoint

*Case*

The path element that adds a cubic curve from the current point to the specified point.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
case addCurveToPoint
```

## Discussion

The element holds two control points and a destination point. See the function [`CGPathAddCurveToPoint`](../cgpathaddcurvetopoint.md).

## See Also

### Constants

- [`CGPathElementType.moveToPoint`](movetopoint.md) — The path element that starts a new subpath.
- [`CGPathElementType.addLineToPoint`](addlinetopoint.md) — The path element that adds a line from the current point to a new point.
- [`CGPathElementType.addQuadCurveToPoint`](addquadcurvetopoint.md) — The path element that adds a quadratic curve from the current point to the specified point.
- [`CGPathElementType.closeSubpath`](closesubpath.md) — The path element that closes and completes a subpath. The element does not contain any points. See the function [`closeSubpath()`](../cgmutablepath/closesubpath().md).
