---
title: "addLine(to:transform:)"
path: /documentation/coregraphics/cgmutablepath/addline(to:transform:)
url: https://developer.apple.com/documentation/coregraphics/cgmutablepath/addline(to:transform:)
kind: method
module: Core Graphics
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 7.0+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# addLine(to:transform:)

*Instance Method*

Appends a straight line segment from the current point to the specified point.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 7.0+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func addLine(to point: CGPoint, transform: CGAffineTransform = .identity)
```

## Parameters

- `point`: The location, in user space coordinates, for the end of the new line segment.
- `transform`: An affine transform to apply to the point before adding to the path. Defaults to the identity transform if not specified.

## Discussion

After adding the line segment, the current point is set to the endpoint of the line segment.

## See Also

### Constructing a Graphics Path

- [`move(to:transform:)`](move(to_transform_)~bb8720.md) — Begins a new subpath at the specified point.
- [`addLines(between:transform:)`](addlines(between_transform_)~da7c5f.md) — Adds a sequence of connected straight-line segments to the path.
- [`addRect(_:transform:)`](addrect(__transform_)~099c0a.md) — Adds a rectangular subpath to the path.
- [`addRects(_:transform:)`](addrects(__transform_)~3574e9.md) — Adds a set of rectangular subpaths to the path.
- [`addEllipse(in:transform:)`](addellipse(in_transform_)~a6f652.md) — Adds an ellipse that fits inside the specified rectangle.
- [`addRoundedRect(in:cornerWidth:cornerHeight:transform:)`](addroundedrect(in_cornerwidth_cornerheight_transform_)~254ae9.md) — Adds a subpath to the path, in the shape of a rectangle with rounded corners.
- [`addArc(center:radius:startAngle:endAngle:clockwise:transform:)`](addarc(center_radius_startangle_endangle_clockwise_transform_)~7d0a8b.md) — Adds an arc of a circle to the path, specified with a radius and angles.
- [`addArc(tangent1End:tangent2End:radius:transform:)`](addarc(tangent1end_tangent2end_radius_transform_)~dc38ec.md) — Adds an arc of a circle to the path, specified with a radius and two tangent lines.
- [`addRelativeArc(center:radius:startAngle:delta:transform:)`](addrelativearc(center_radius_startangle_delta_transform_)~b4a37b.md) — Adds an arc of a circle to the path, specified with a radius and a difference in angle.
- [`addCurve(to:control1:control2:transform:)`](addcurve(to_control1_control2_transform_)~3574d8.md) — Adds a cubic Bézier curve to the path, with the specified end point and control points.
- [`addQuadCurve(to:control:transform:)`](addquadcurve(to_control_transform_)~e0f1a5.md) — Adds a quadratic Bézier curve to the path, with the specified end point and control point.
- [`addPath(_:transform:)`](addpath(__transform_)~ce26fc.md) — Appends another path object to the path.
- [`closeSubpath()`](closesubpath().md) — Closes and completes a subpath in a mutable graphics path.
