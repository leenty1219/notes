---
title: "CGSizeApplyAffineTransform(_:_:)"
path: /documentation/coregraphics/cgsizeapplyaffinetransform(_:_:)
url: https://developer.apple.com/documentation/coregraphics/cgsizeapplyaffinetransform(_:_:)
kind: func
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# CGSizeApplyAffineTransform(_:_:)

*Function*

Returns the height and width resulting from a transformation of an existing height and width.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func CGSizeApplyAffineTransform(_ size: CGSize, _ t: CGAffineTransform) -> CGSize
```

## Parameters

- `size`: A size that specifies the height and width to transform.
- `t`: The affine transform to apply.

## Return Value

A new size resulting from applying the specified affine transform to the existing size.

## See Also

### Applying Affine Transformations

- [`CGPointApplyAffineTransform(_:_:)`](cgpointapplyaffinetransform(____)~28f491.md) — Returns the point resulting from an affine transformation of an existing point.
- [`CGRectApplyAffineTransform(_:_:)`](cgrectapplyaffinetransform(____)~fe223b.md) — Applies an affine transform to a rectangle.
