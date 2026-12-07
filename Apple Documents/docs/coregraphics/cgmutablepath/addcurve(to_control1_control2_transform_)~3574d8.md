---
title: "addCurve(to:control1:control2:transform:)"
path: /documentation/coregraphics/cgmutablepath/addcurve(to:control1:control2:transform:)
url: https://developer.apple.com/documentation/coregraphics/cgmutablepath/addcurve(to:control1:control2:transform:)
kind: method
module: Core Graphics
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 7.0+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# addCurve(to:control1:control2:transform:)

*Instance Method*

Adds a cubic Bézier curve to the path, with the specified end point and control points.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 7.0+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func addCurve(to end: CGPoint, control1: CGPoint, control2: CGPoint, transform: CGAffineTransform = .identity)
```

## Parameters

- `end`: The point, in user space coordinates, at which to end the curve.
- `control1`: The first control point of the curve, in user space coordinates.
- `control2`: The second control point of the curve, in user space coordinates.
- `transform`: An affine transform to apply to the curve before adding to the path. Defaults to the identity transform if not specified.

## Discussion

This method constructs a curve starting from the path’s current point and ending at the specified end point, with curvature defined by the two control points. After this method appends that curve to the current path, the end point of the curve becomes the path’s current point.

## See Also

### Constructing a Graphics Path

- [`move(to:transform:)`](move(to_transform_)~bb8720.md) — Begins a new subpath at the specified point.
- [`addLine(to:transform:)`](addline(to_transform_)~db23f4.md) — Appends a straight line segment from the current point to the specified point.
- [`addLines(between:transform:)`](addlines(between_transform_)~da7c5f.md) — Adds a sequence of connected straight-line segments to the path.
- [`addRect(_:transform:)`](addrect(__transform_)~099c0a.md) — Adds a rectangular subpath to the path.
- [`addRects(_:transform:)`](addrects(__transform_)~3574e9.md) — Adds a set of rectangular subpaths to the path.
- [`addEllipse(in:transform:)`](addellipse(in_transform_)~a6f652.md) — Adds an ellipse that fits inside the specified rectangle.
- [`addRoundedRect(in:cornerWidth:cornerHeight:transform:)`](addroundedrect(in_cornerwidth_cornerheight_transform_)~254ae9.md) — Adds a subpath to the path, in the shape of a rectangle with rounded corners.
- [`addArc(center:radius:startAngle:endAngle:clockwise:transform:)`](addarc(center_radius_startangle_endangle_clockwise_transform_)~7d0a8b.md) — Adds an arc of a circle to the path, specified with a radius and angles.
- [`addArc(tangent1End:tangent2End:radius:transform:)`](addarc(tangent1end_tangent2end_radius_transform_)~dc38ec.md) — Adds an arc of a circle to the path, specified with a radius and two tangent lines.
- [`addRelativeArc(center:radius:startAngle:delta:transform:)`](addrelativearc(center_radius_startangle_delta_transform_)~b4a37b.md) — Adds an arc of a circle to the path, specified with a radius and a difference in angle.
- [`addQuadCurve(to:control:transform:)`](addquadcurve(to_control_transform_)~e0f1a5.md) — Adds a quadratic Bézier curve to the path, with the specified end point and control point.
- [`addPath(_:transform:)`](addpath(__transform_)~ce26fc.md) — Appends another path object to the path.
- [`closeSubpath()`](closesubpath().md) — Closes and completes a subpath in a mutable graphics path.
