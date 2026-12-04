---
title: "init(CGPoint:)"
path: /documentation/foundation/nsvalue/init(cgpoint:)
url: https://developer.apple.com/documentation/foundation/nsvalue/init(cgpoint:)
kind: init
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(CGPoint:)

*Initializer*

Creates a new value object containing the specified CoreGraphics point structure.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init(CGPoint point: CGPoint)
```
*Platforms: iOS, iPadOS, Mac Catalyst, tvOS, visionOS, watchOS*

```swift
init(cgPoint point: CGPoint)
```
*Platforms: iOS, iPadOS, Mac Catalyst, tvOS, visionOS, watchOS*

## Parameters

- `point`: The value for the new object.

## Return Value

A new value object that contains the point information.

## See Also

### Related Documentation

- [`CGPoint`](../../corefoundation/cgpoint.md)

### Working with CoreGraphics Geometry Values

- [`init(CGVector:)`](init(cgvector_)~67b3d3.md) — Creates a new value object containing the specified CoreGraphics vector structure.
- [`init(CGSize:)`](init(cgsize_)~bb66ad.md) — Creates a new value object containing the specified CoreGraphics size structure.
- [`init(CGRect:)`](init(cgrect_)~cbee26.md) — Creates a new value object containing the specified CoreGraphics rectangle structure.
- [`init(CGAffineTransform:)`](init(cgaffinetransform_)~653484.md) — Creates a new value object containing the specified CoreGraphics affine transform structure.
- [`cgPointValue`](cgpointvalue.md) — Returns the CoreGraphics point structure representation of the value.
- [`cgVectorValue`](cgvectorvalue.md) — Returns the CoreGraphics vector structure representation of the value.
- [`cgSizeValue`](cgsizevalue.md) — Returns the CoreGraphics size structure representation of the value.
- [`cgRectValue`](cgrectvalue.md) — Returns the CoreGraphics rectangle structure representation of the value.
- [`cgAffineTransformValue`](cgaffinetransformvalue.md) — Returns the CoreGraphics affine transform representation of the value.
