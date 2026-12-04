---
title: "clear(_:)"
path: /documentation/coregraphics/cgcontext/clear(_:)
url: https://developer.apple.com/documentation/coregraphics/cgcontext/clear(_:)
kind: method
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# clear(_:)

*Instance Method*

Paints a transparent rectangle.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func clear(_ rect: CGRect)
```

## Parameters

- `rect`: The rectangle, in user space coordinates.

## Discussion

If the provided context is a window or bitmap context, Core Graphics clears the rectangle. For other context types, Core Graphics fills the rectangle in a device-dependent manner. However, you should not use this function in contexts other than window or bitmap contexts.

## See Also

### Drawing Shapes

- [`fill(_:)`](fill(__)-7a0rk~fb2913.md) — Paints the area contained within the provided rectangle, using the fill color in the current graphics state.
- [`fill(_:)`](fill(__)-6jc4y~7831bb.md) — Paints the areas contained within the provided rectangles, using the fill color in the current graphics state.
- [`fillEllipse(in:)`](fillellipse(in_)~a3cbcc.md) — Paints the area of the ellipse that fits inside the provided rectangle, using the fill color in the current graphics state.
- [`stroke(_:)`](stroke(__)~844297.md) — Paints a rectangular path.
- [`stroke(_:width:)`](stroke(__width_)~6f17b2.md) — Paints a rectangular path, using the specified line width.
- [`strokeEllipse(in:)`](strokeellipse(in_)~a5329e.md) — Strokes an ellipse that fits inside the specified rectangle.
- [`strokeLineSegments(between:)`](strokelinesegments(between_)~01c53f.md) — Strokes a sequence of line segments.
