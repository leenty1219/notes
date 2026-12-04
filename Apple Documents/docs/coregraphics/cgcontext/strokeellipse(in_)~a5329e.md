---
title: "strokeEllipse(in:)"
path: /documentation/coregraphics/cgcontext/strokeellipse(in:)
url: https://developer.apple.com/documentation/coregraphics/cgcontext/strokeellipse(in:)
kind: method
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# strokeEllipse(in:)

*Instance Method*

Strokes an ellipse that fits inside the specified rectangle.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func strokeEllipse(in rect: CGRect)
```

## Parameters

- `rect`: A rectangle that defines the area for the ellipse to fit in.

## Discussion

The current path is cleared as a side effect of calling this function.

## See Also

### Drawing Shapes

- [`clear(_:)`](clear(__)~eda919.md) — Paints a transparent rectangle.
- [`fill(_:)`](fill(__)-7a0rk~fb2913.md) — Paints the area contained within the provided rectangle, using the fill color in the current graphics state.
- [`fill(_:)`](fill(__)-6jc4y~7831bb.md) — Paints the areas contained within the provided rectangles, using the fill color in the current graphics state.
- [`fillEllipse(in:)`](fillellipse(in_)~a3cbcc.md) — Paints the area of the ellipse that fits inside the provided rectangle, using the fill color in the current graphics state.
- [`stroke(_:)`](stroke(__)~844297.md) — Paints a rectangular path.
- [`stroke(_:width:)`](stroke(__width_)~6f17b2.md) — Paints a rectangular path, using the specified line width.
- [`strokeLineSegments(between:)`](strokelinesegments(between_)~01c53f.md) — Strokes a sequence of line segments.
