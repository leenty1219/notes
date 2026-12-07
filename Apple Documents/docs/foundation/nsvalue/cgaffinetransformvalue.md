---
title: "cgAffineTransformValue"
path: /documentation/foundation/nsvalue/cgaffinetransformvalue
url: https://developer.apple.com/documentation/foundation/nsvalue/cgaffinetransformvalue
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# cgAffineTransformValue

*Instance Property*

Returns the CoreGraphics affine transform representation of the value.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var cgAffineTransformValue: CGAffineTransform { get }
```

## Return Value

The CoreGraphics affine transform representation of the value.

## See Also

### Related Documentation

- [CGAffineTransform](../../coregraphics/cgaffinetransform.md) — An affine transformation matrix for use in drawing 2D graphics.

### Working with CoreGraphics Geometry Values

- [`init(CGPoint:)`](init(cgpoint_)~fce9e9.md) — Creates a new value object containing the specified CoreGraphics point structure.
- [`init(CGVector:)`](init(cgvector_)~67b3d3.md) — Creates a new value object containing the specified CoreGraphics vector structure.
- [`init(CGSize:)`](init(cgsize_)~bb66ad.md) — Creates a new value object containing the specified CoreGraphics size structure.
- [`init(CGRect:)`](init(cgrect_)~cbee26.md) — Creates a new value object containing the specified CoreGraphics rectangle structure.
- [`init(CGAffineTransform:)`](init(cgaffinetransform_)~653484.md) — Creates a new value object containing the specified CoreGraphics affine transform structure.
- [`cgPointValue`](cgpointvalue.md) — Returns the CoreGraphics point structure representation of the value.
- [`cgVectorValue`](cgvectorvalue.md) — Returns the CoreGraphics vector structure representation of the value.
- [`cgSizeValue`](cgsizevalue.md) — Returns the CoreGraphics size structure representation of the value.
- [`cgRectValue`](cgrectvalue.md) — Returns the CoreGraphics rectangle structure representation of the value.
