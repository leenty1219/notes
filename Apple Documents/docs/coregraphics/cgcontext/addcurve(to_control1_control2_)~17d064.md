---
title: "addCurve(to:control1:control2:)"
path: /documentation/coregraphics/cgcontext/addcurve(to:control1:control2:)
url: https://developer.apple.com/documentation/coregraphics/cgcontext/addcurve(to:control1:control2:)
kind: method
module: Core Graphics
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 7.0+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# addCurve(to:control1:control2:)

*Instance Method*

Adds a cubic Bézier curve to the current path, with the specified end point and control points.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 7.0+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func addCurve(to end: CGPoint, control1: CGPoint, control2: CGPoint)
```

## Parameters

- `end`: The point, in user space coordinates, at which to end the curve.
- `control1`: The first control point of the curve, in user space coordinates.
- `control2`: The second control point of the curve, in user space coordinates.

## Discussion

This method constructs a curve starting from the path’s current point and ending at the specified end point, with curvature defined by the two control points. After this method appends that curve to the current path, the end point of the curve becomes the path’s current point.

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
- [`addArc(tangent1End:tangent2End:radius:)`](addarc(tangent1end_tangent2end_radius_)~22406f.md) — Adds an arc of a circle to the current path, specified with a radius and two tangent lines.
- [`addQuadCurve(to:control:)`](addquadcurve(to_control_)~1a0943.md) — Adds a quadratic Bézier curve to the current path, with the specified end point and control point.
- [`addPath(_:)`](addpath(__)~47b8b4.md) — Adds a previously created path object to the current path in a graphics context.
- [`closePath()`](closepath().md) — Closes and terminates the current path’s subpath.
- [`path`](path.md) — Returns a path object built from the current path information in a graphics context.
- [`replacePathWithStrokedPath()`](replacepathwithstrokedpath().md) — Replaces the path in the graphics context with the stroked version of the path.
