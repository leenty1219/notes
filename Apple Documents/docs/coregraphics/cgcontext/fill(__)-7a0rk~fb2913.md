---
title: "fill(_:)"
path: /documentation/coregraphics/cgcontext/fill(_:)-7a0rk
url: https://developer.apple.com/documentation/coregraphics/cgcontext/fill(_:)-7a0rk
kind: method
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# fill(_:)

*Instance Method*

Paints the area contained within the provided rectangle, using the fill color in the current graphics state.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func fill(_ rect: CGRect)
```

## Parameters

- `rect`: A rectangle, in user space coordinates.

## Discussion

The current path is cleared as a side effect of calling this function.

## See Also

### Drawing Shapes

- [`clear(_:)`](clear(__)~eda919.md) — Paints a transparent rectangle.
- [`fill(_:)`](fill(__)-6jc4y~7831bb.md) — Paints the areas contained within the provided rectangles, using the fill color in the current graphics state.
- [`fillEllipse(in:)`](fillellipse(in_)~a3cbcc.md) — Paints the area of the ellipse that fits inside the provided rectangle, using the fill color in the current graphics state.
- [`stroke(_:)`](stroke(__)~844297.md) — Paints a rectangular path.
- [`stroke(_:width:)`](stroke(__width_)~6f17b2.md) — Paints a rectangular path, using the specified line width.
- [`strokeEllipse(in:)`](strokeellipse(in_)~a5329e.md) — Strokes an ellipse that fits inside the specified rectangle.
- [`strokeLineSegments(between:)`](strokelinesegments(between_)~01c53f.md) — Strokes a sequence of line segments.
