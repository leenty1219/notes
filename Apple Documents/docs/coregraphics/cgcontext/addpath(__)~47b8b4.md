---
title: "addPath(_:)"
path: /documentation/coregraphics/cgcontext/addpath(_:)
url: https://developer.apple.com/documentation/coregraphics/cgcontext/addpath(_:)
kind: method
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# addPath(_:)

*Instance Method*

Adds a previously created path object to the current path in a graphics context.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func addPath(_ path: CGPath)
```

## Parameters

- `path`: A previously created path object. See [`CGPath`](../cgpath.md).

## Discussion

If the source path is non-empty, then its path elements are appended in order onto the current path. The current transformation matrix (CTM) is applied to the points before adding them to the path.

After the call completes, the start point and current point of the path are those of the last subpath in `path`.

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
- [`addCurve(to:control1:control2:)`](addcurve(to_control1_control2_)~17d064.md) — Adds a cubic Bézier curve to the current path, with the specified end point and control points.
- [`addQuadCurve(to:control:)`](addquadcurve(to_control_)~1a0943.md) — Adds a quadratic Bézier curve to the current path, with the specified end point and control point.
- [`closePath()`](closepath().md) — Closes and terminates the current path’s subpath.
- [`path`](path.md) — Returns a path object built from the current path information in a graphics context.
- [`replacePathWithStrokedPath()`](replacepathwithstrokedpath().md) — Replaces the path in the graphics context with the stroked version of the path.
