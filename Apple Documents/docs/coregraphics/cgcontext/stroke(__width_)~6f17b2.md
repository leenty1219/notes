---
title: "stroke(_:width:)"
path: /documentation/coregraphics/cgcontext/stroke(_:width:)
url: https://developer.apple.com/documentation/coregraphics/cgcontext/stroke(_:width:)
kind: method
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# stroke(_:width:)

*Instance Method*

Paints a rectangular path, using the specified line width.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func stroke(_ rect: CGRect, width: CGFloat)
```

## Parameters

- `rect`: A rectangle, in user space coordinates.
- `width`: A value, in user space units, that is greater than zero. This value does not affect the line width values in the current graphics state.

## Discussion

Aside from the line width value, Core Graphics uses the current attributes of the graphics state (such as stroke color) to paint the line. The line straddles the path, with half of the total width on either side.

The current path is cleared as a side effect of calling this function.

## See Also

### Drawing Shapes

- [`clear(_:)`](clear(__)~eda919.md) — Paints a transparent rectangle.
- [`fill(_:)`](fill(__)-7a0rk~fb2913.md) — Paints the area contained within the provided rectangle, using the fill color in the current graphics state.
- [`fill(_:)`](fill(__)-6jc4y~7831bb.md) — Paints the areas contained within the provided rectangles, using the fill color in the current graphics state.
- [`fillEllipse(in:)`](fillellipse(in_)~a3cbcc.md) — Paints the area of the ellipse that fits inside the provided rectangle, using the fill color in the current graphics state.
- [`stroke(_:)`](stroke(__)~844297.md) — Paints a rectangular path.
- [`strokeEllipse(in:)`](strokeellipse(in_)~a5329e.md) — Strokes an ellipse that fits inside the specified rectangle.
- [`strokeLineSegments(between:)`](strokelinesegments(between_)~01c53f.md) — Strokes a sequence of line segments.
