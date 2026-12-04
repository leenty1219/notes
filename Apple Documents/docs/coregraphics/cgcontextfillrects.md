---
title: "CGContextFillRects"
path: /documentation/coregraphics/cgcontextfillrects
url: https://developer.apple.com/documentation/coregraphics/cgcontextfillrects
kind: func
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# CGContextFillRects

*Function*

Paints the areas contained within the provided rectangles, using the fill color in the current graphics state.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+

```occ
extern void CGContextFillRects(CGContextRef c, const CGRect *rects, size_t count);
```

## Parameters

- `c`: A graphics context .
- `rects`: An array of rectangles, in user space coordinates.
- `count`: The number rectangles in the  `rects` array.

## Discussion

The current path is cleared as a side effect of calling this function.

## See Also

### Drawing Shapes

- [`clear(_:)`](cgcontext/clear(__)~eda919.md) — Paints a transparent rectangle.
- [`fill(_:)`](cgcontext/fill(__)-7a0rk~fb2913.md) — Paints the area contained within the provided rectangle, using the fill color in the current graphics state.
- [`fillEllipse(in:)`](cgcontext/fillellipse(in_)~a3cbcc.md) — Paints the area of the ellipse that fits inside the provided rectangle, using the fill color in the current graphics state.
- [`stroke(_:)`](cgcontext/stroke(__)~844297.md) — Paints a rectangular path.
- [`stroke(_:width:)`](cgcontext/stroke(__width_)~6f17b2.md) — Paints a rectangular path, using the specified line width.
- [`strokeEllipse(in:)`](cgcontext/strokeellipse(in_)~a5329e.md) — Strokes an ellipse that fits inside the specified rectangle.
- [`CGContextStrokeLineSegments`](cgcontextstrokelinesegments.md) — Strokes a sequence of line segments.
