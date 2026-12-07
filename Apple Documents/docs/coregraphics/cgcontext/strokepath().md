---
title: "strokePath()"
path: /documentation/coregraphics/cgcontext/strokepath()
url: https://developer.apple.com/documentation/coregraphics/cgcontext/strokepath()
kind: method
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# strokePath()

*Instance Method*

Paints a line along the current path.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func strokePath()
```

## Discussion

The line width and stroke color of the context’s graphics state are used to paint the path. The current path is cleared as a side effect of calling this function.

## See Also

### Drawing the Current Graphics Path

- [`drawPath(using:)`](drawpath(using_)~57146a.md) — Draws the current path using the provided drawing mode.
- [`CGPathDrawingMode`](../cgpathdrawingmode.md) — Options for rendering a path.
- [`fillPath(using:)`](fillpath(using_)~fdc08a.md) — Paints the area within the current path, as determined by the specified fill rule.
