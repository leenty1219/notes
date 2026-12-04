---
title: "strokeLineSegments(between:)"
path: /documentation/coregraphics/cgcontext/strokelinesegments(between:)
url: https://developer.apple.com/documentation/coregraphics/cgcontext/strokelinesegments(between:)
kind: method
module: Core Graphics
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 7.0+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# strokeLineSegments(between:)

*Instance Method*

Strokes a sequence of line segments.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 7.0+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func strokeLineSegments(between points: [CGPoint])
```

## Parameters

- `points`: An array of points, organized as pairs—the starting point of a line segment followed by the ending point of a line segment. For example, the first point in the array specifies the starting position of the first line, the second point specifies the ending position of the first line, the third point specifies the starting position of the second line, and so forth.

## Discussion

This function creates a new path, adds the individual line segments to the path, and then strokes the path. The current path is cleared as a side effect of calling this function.

## See Also

### Drawing Shapes

- [`clear(_:)`](clear(__)~eda919.md) — Paints a transparent rectangle.
- [`fill(_:)`](fill(__)-7a0rk~fb2913.md) — Paints the area contained within the provided rectangle, using the fill color in the current graphics state.
- [`fill(_:)`](fill(__)-6jc4y~7831bb.md) — Paints the areas contained within the provided rectangles, using the fill color in the current graphics state.
- [`fillEllipse(in:)`](fillellipse(in_)~a3cbcc.md) — Paints the area of the ellipse that fits inside the provided rectangle, using the fill color in the current graphics state.
- [`stroke(_:)`](stroke(__)~844297.md) — Paints a rectangular path.
- [`stroke(_:width:)`](stroke(__width_)~6f17b2.md) — Paints a rectangular path, using the specified line width.
- [`strokeEllipse(in:)`](strokeellipse(in_)~a5329e.md) — Strokes an ellipse that fits inside the specified rectangle.
