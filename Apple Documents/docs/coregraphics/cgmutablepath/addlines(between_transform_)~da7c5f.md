---
title: "addLines(between:transform:)"
path: /documentation/coregraphics/cgmutablepath/addlines(between:transform:)
url: https://developer.apple.com/documentation/coregraphics/cgmutablepath/addlines(between:transform:)
kind: method
module: Core Graphics
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 7.0+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# addLines(between:transform:)

*Instance Method*

Adds a sequence of connected straight-line segments to the path.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 7.0+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func addLines(between points: [CGPoint], transform: CGAffineTransform = .identity)
```

## Parameters

- `points`: An array of values that specify the start and end points of the line segments to draw. Each point in the array specifies a position in user space. The first point in the array specifies the initial starting point.
- `transform`: An affine transform to apply to the points before adding to the path. Defaults to the identity transform if not specified.

## Discussion

Calling this convenience method is equivalent to calling the [`move(to:transform:)`](move(to_transform_)~bb8720.md) method with the first value in the `points` array, then calling the [`addLine(to:transform:)`](addline(to_transform_)~db23f4.md) method for each subsequent point until the array is exhausted. After calling this method, the path’s current point is the last point in the array.

## See Also

### Constructing a Graphics Path

- [`move(to:transform:)`](move(to_transform_)~bb8720.md) — Begins a new subpath at the specified point.
- [`addLine(to:transform:)`](addline(to_transform_)~db23f4.md) — Appends a straight line segment from the current point to the specified point.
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
