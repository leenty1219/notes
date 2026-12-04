---
title: "addEllipse(in:)"
path: /documentation/coregraphics/cgcontext/addellipse(in:)
url: https://developer.apple.com/documentation/coregraphics/cgcontext/addellipse(in:)
kind: method
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# addEllipse(in:)

*Instance Method*

Adds an ellipse that fits inside the specified rectangle.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func addEllipse(in rect: CGRect)
```

## Parameters

- `rect`: A rectangle that defines the area for the ellipse to fit in.

## Discussion

The ellipse is approximated by a sequence of Bézier curves. Its center is the midpoint of the rectangle defined by the `rect` parameter. If the rectangle is square, then the ellipse is circular with a radius equal to one-half the width (or height) of the rectangle. If the `rect` parameter specifies a rectangular shape, then the major and minor axes of the ellipse are defined by the width and height of the rectangle.

The ellipse forms a complete subpath of the path—that is, the ellipse drawing starts with a move-to operation and ends with a close-subpath operation, with all moves oriented in the clockwise direction.

## See Also

### Constructing a Current Graphics Path

- [`beginPath()`](beginpath().md) — Creates a new empty path in a graphics context.
- [`move(to:)`](move(to_)~bed8a5.md) — Begins a new subpath at the specified point.
- [`addLine(to:)`](addline(to_)~baa205.md) — Appends a straight line segment from the current point to the specified point.
- [`addLines(between:)`](addlines(between_)~f59893.md) — Adds a sequence of connected straight-line segments to the current path.
- [`addRect(_:)`](addrect(__)~337726.md) — Adds a rectangular path to the current path.
- [`addRects(_:)`](addrects(__)~e9f7f6.md) — Adds a set of rectangular paths to the current path.
- [`addArc(center:radius:startAngle:endAngle:clockwise:)`](addarc(center_radius_startangle_endangle_clockwise_)~214a0e.md) — Adds an arc of a circle to the current path, specified with a radius and angles.
- [`addArc(tangent1End:tangent2End:radius:)`](addarc(tangent1end_tangent2end_radius_)~22406f.md) — Adds an arc of a circle to the current path, specified with a radius and two tangent lines.
- [`addCurve(to:control1:control2:)`](addcurve(to_control1_control2_)~17d064.md) — Adds a cubic Bézier curve to the current path, with the specified end point and control points.
- [`addQuadCurve(to:control:)`](addquadcurve(to_control_)~1a0943.md) — Adds a quadratic Bézier curve to the current path, with the specified end point and control point.
- [`addPath(_:)`](addpath(__)~47b8b4.md) — Adds a previously created path object to the current path in a graphics context.
- [`closePath()`](closepath().md) — Closes and terminates the current path’s subpath.
- [`path`](path.md) — Returns a path object built from the current path information in a graphics context.
- [`replacePathWithStrokedPath()`](replacepathwithstrokedpath().md) — Replaces the path in the graphics context with the stroked version of the path.
