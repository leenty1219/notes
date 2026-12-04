---
title: "addArc(tangent1End:tangent2End:radius:)"
path: /documentation/coregraphics/cgcontext/addarc(tangent1end:tangent2end:radius:)
url: https://developer.apple.com/documentation/coregraphics/cgcontext/addarc(tangent1end:tangent2end:radius:)
kind: method
module: Core Graphics
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 7.0+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# addArc(tangent1End:tangent2End:radius:)

*Instance Method*

Adds an arc of a circle to the current path, specified with a radius and two tangent lines.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 7.0+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func addArc(tangent1End: CGPoint, tangent2End: CGPoint, radius: CGFloat)
```

## Parameters

- `tangent1End`: The end point, in user space coordinates, for the first tangent line to be used in constructing the arc. (The start point for this tangent line is the path’s current point.)
- `tangent2End`: The end point, in user space coordinates, for the second tangent line to be used in constructing the arc. (The start point for this tangent line is the `tangent1End` point.)
- `radius`: The radius of the arc, in user space coordinates.

## Discussion

This method calculates two tangent lines—the first from the current point to the `tangent1End` point, and the second from the `tangent1End` point to the `tangent2End` point—then calculates the start and end points for a circular arc of the specified radius such that the arc is tangent to both lines. Finally, this method approximates that arc with a sequence of cubic Bézier curves and appends those curves to the current path.

If the starting point of the arc (that is, the point where a circle of the specified radius must meet the first tangent line in order to also be tangent to the second line) is not the current point, this method appends a straight line segment from the current point to the starting point of the arc.

The ending point of the arc (that is, the point where a circle of the specified radius must meet the second tangent line in order to also be tangent to the first line) becomes the new current point of the path.

## See Also

### Constructing a Current Graphics Path

- [`beginPath()`](beginpath().md) — Creates a new empty path in a graphics context.
- [`move(to:)`](move(to_)~bed8a5.md) — Begins a new subpath at the specified point.
- [`addLine(to:)`](addline(to_)~baa205.md) — Appends a straight line segment from the current point to the specified point.
- [`addLines(between:)`](addlines(between_)~f59893.md) — Adds a sequence of connected straight-line segments to the current path.
- [`addRect(_:)`](addrect(__)~337726.md) — Adds a rectangular path to the current path.
- [`addRects(_:)`](addrects(__)~e9f7f6.md) — Adds a set of rectangular paths to the current path.
- [`addEllipse(in:)`](addellipse(in_)~bcf7e8.md) — Adds an ellipse that fits inside the specified rectangle.
- [`addArc(center:radius:startAngle:endAngle:clockwise:)`](addarc(center_radius_startangle_endangle_clockwise_)~214a0e.md) — Adds an arc of a circle to the current path, specified with a radius and angles.
- [`addCurve(to:control1:control2:)`](addcurve(to_control1_control2_)~17d064.md) — Adds a cubic Bézier curve to the current path, with the specified end point and control points.
- [`addQuadCurve(to:control:)`](addquadcurve(to_control_)~1a0943.md) — Adds a quadratic Bézier curve to the current path, with the specified end point and control point.
- [`addPath(_:)`](addpath(__)~47b8b4.md) — Adds a previously created path object to the current path in a graphics context.
- [`closePath()`](closepath().md) — Closes and terminates the current path’s subpath.
- [`path`](path.md) — Returns a path object built from the current path information in a graphics context.
- [`replacePathWithStrokedPath()`](replacepathwithstrokedpath().md) — Replaces the path in the graphics context with the stroked version of the path.
