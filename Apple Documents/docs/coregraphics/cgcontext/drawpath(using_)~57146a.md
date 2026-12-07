---
title: "drawPath(using:)"
path: /documentation/coregraphics/cgcontext/drawpath(using:)
url: https://developer.apple.com/documentation/coregraphics/cgcontext/drawpath(using:)
kind: method
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# drawPath(using:)

*Instance Method*

Draws the current path using the provided drawing mode.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func drawPath(using mode: CGPathDrawingMode)
```

## Parameters

- `mode`: A path drawing mode constant—[`CGPathDrawingMode.fill`](../cgpathdrawingmode/fill.md), [`CGPathDrawingMode.eoFill`](../cgpathdrawingmode/eofill.md), [`CGPathDrawingMode.stroke`](../cgpathdrawingmode/stroke.md), [`CGPathDrawingMode.fillStroke`](../cgpathdrawingmode/fillstroke.md), or [`CGPathDrawingMode.eoFillStroke`](../cgpathdrawingmode/eofillstroke.md). For a discussion of these constants, see [`CGPath`](../cgpath.md).

## Discussion

The current path is cleared as a side effect of calling this function.

## See Also

### Drawing the Current Graphics Path

- [`CGPathDrawingMode`](../cgpathdrawingmode.md) — Options for rendering a path.
- [`fillPath(using:)`](fillpath(using_)~fdc08a.md) — Paints the area within the current path, as determined by the specified fill rule.
- [`strokePath()`](strokepath().md) — Paints a line along the current path.
