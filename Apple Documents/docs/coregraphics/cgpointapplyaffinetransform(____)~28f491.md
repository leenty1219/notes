---
title: "CGPointApplyAffineTransform(_:_:)"
path: /documentation/coregraphics/cgpointapplyaffinetransform(_:_:)
url: https://developer.apple.com/documentation/coregraphics/cgpointapplyaffinetransform(_:_:)
kind: func
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# CGPointApplyAffineTransform(_:_:)

*Function*

Returns the point resulting from an affine transformation of an existing point.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func CGPointApplyAffineTransform(_ point: CGPoint, _ t: CGAffineTransform) -> CGPoint
```

## Parameters

- `point`: A point that specifies the x- and y-coordinates to transform.
- `t`: The affine transform to apply.

## Return Value

A new point resulting from applying the specified affine transform to the existing point.

## See Also

### Applying Affine Transformations

- [`CGSizeApplyAffineTransform(_:_:)`](cgsizeapplyaffinetransform(____)~7bc325.md) — Returns the height and width resulting from a transformation of an existing height and width.
- [`CGRectApplyAffineTransform(_:_:)`](cgrectapplyaffinetransform(____)~fe223b.md) — Applies an affine transform to a rectangle.
