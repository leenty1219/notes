---
title: "CGContextStrokeLineSegments"
path: /documentation/coregraphics/cgcontextstrokelinesegments
url: https://developer.apple.com/documentation/coregraphics/cgcontextstrokelinesegments
kind: func
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# CGContextStrokeLineSegments

*Function*

Strokes a sequence of line segments.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+

```occ
extern void CGContextStrokeLineSegments(CGContextRef c, const CGPoint *points, size_t count);
```

## Parameters

- `c`: A graphics context.
- `points`: An array of points, organized as pairs—the starting point of a line segment followed by the ending point of a line segment. For example, the first point in the array specifies the starting position of the first line, the second point specifies the ending position of the first line, the third point specifies the starting position of the second line, and so forth.
- `count`: The number of points in the `points` array.

## Discussion

This function creates a new path, adds the individual line segments to the path, and then strokes the path. The current path is cleared as a side effect of calling this function.

## See Also

### Drawing Shapes

- [`clear(_:)`](cgcontext/clear(__)~eda919.md) — Paints a transparent rectangle.
- [`fill(_:)`](cgcontext/fill(__)-7a0rk~fb2913.md) — Paints the area contained within the provided rectangle, using the fill color in the current graphics state.
- [`CGContextFillRects`](cgcontextfillrects.md) — Paints the areas contained within the provided rectangles, using the fill color in the current graphics state.
- [`fillEllipse(in:)`](cgcontext/fillellipse(in_)~a3cbcc.md) — Paints the area of the ellipse that fits inside the provided rectangle, using the fill color in the current graphics state.
- [`stroke(_:)`](cgcontext/stroke(__)~844297.md) — Paints a rectangular path.
- [`stroke(_:width:)`](cgcontext/stroke(__width_)~6f17b2.md) — Paints a rectangular path, using the specified line width.
- [`strokeEllipse(in:)`](cgcontext/strokeellipse(in_)~a5329e.md) — Strokes an ellipse that fits inside the specified rectangle.
