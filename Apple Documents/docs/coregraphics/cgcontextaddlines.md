---
title: "CGContextAddLines"
path: /documentation/coregraphics/cgcontextaddlines
url: https://developer.apple.com/documentation/coregraphics/cgcontextaddlines
kind: func
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# CGContextAddLines

*Function*

Adds a sequence of connected straight-line segments to the current path.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+

```occ
extern void CGContextAddLines(CGContextRef c, const CGPoint *points, size_t count);
```

## Parameters

- `c`: A graphics context .
- `points`: An array of values that specify the start and end points of the line segments to draw. Each point in the array specifies a position in user space. The first point in the array specifies the initial starting point.
- `count`: The number of elements in the `points` array.

## Discussion

This is a convenience function that moves to the first point in the sequence and then adds a line to each of the other points, sequentially.

## See Also

### Constructing a Current Graphics Path

- [`beginPath()`](cgcontext/beginpath().md) — Creates a new empty path in a graphics context.
- [`CGContextMoveToPoint`](cgcontextmovetopoint.md) — Begins a new subpath at the point you specify.
- [`CGContextAddLineToPoint`](cgcontextaddlinetopoint.md) — Appends a straight line segment from the current point to the provided point .
- [`addRect(_:)`](cgcontext/addrect(__)~337726.md) — Adds a rectangular path to the current path.
- [`CGContextAddRects`](cgcontextaddrects.md) — Adds a set of rectangular paths to the current path.
- [`addEllipse(in:)`](cgcontext/addellipse(in_)~bcf7e8.md) — Adds an ellipse that fits inside the specified rectangle.
- [`CGContextAddArc`](cgcontextaddarc.md) — Adds an arc of a circle to the current path, possibly preceded by a straight line segment
- [`CGContextAddArcToPoint`](cgcontextaddarctopoint.md) — Adds an arc of a circle to the current path, using a radius and tangent points.
- [`CGContextAddCurveToPoint`](cgcontextaddcurvetopoint.md) — Appends a cubic Bézier curve from the current point, using the provided control points and end point .
- [`CGContextAddQuadCurveToPoint`](cgcontextaddquadcurvetopoint.md) — Appends a quadratic Bézier curve from the current point, using a control point and an end point you specify.
- [`addPath(_:)`](cgcontext/addpath(__)~47b8b4.md) — Adds a previously created path object to the current path in a graphics context.
- [`closePath()`](cgcontext/closepath().md) — Closes and terminates the current path’s subpath.
- [`path`](cgcontext/path.md) — Returns a path object built from the current path information in a graphics context.
- [`replacePathWithStrokedPath()`](cgcontext/replacepathwithstrokedpath().md) — Replaces the path in the graphics context with the stroked version of the path.
