---
title: "init(CGSize:)"
path: /documentation/foundation/nsvalue/init(cgsize:)
url: https://developer.apple.com/documentation/foundation/nsvalue/init(cgsize:)
kind: init
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(CGSize:)

*Initializer*

Creates a new value object containing the specified CoreGraphics size structure.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init(CGSize size: CGSize)
```
*Platforms: iOS, iPadOS, Mac Catalyst, tvOS, visionOS, watchOS*

```swift
init(cgSize size: CGSize)
```
*Platforms: iOS, iPadOS, Mac Catalyst, tvOS, visionOS, watchOS*

## Parameters

- `size`: The value for the new object.

## Return Value

A new value object that contains the size information.

## See Also

### Related Documentation

- [`CGSize`](../../corefoundation/cgsize.md) — A structure that contains width and height values.

### Working with CoreGraphics Geometry Values

- [`init(CGPoint:)`](init(cgpoint_)~fce9e9.md) — Creates a new value object containing the specified CoreGraphics point structure.
- [`init(CGVector:)`](init(cgvector_)~67b3d3.md) — Creates a new value object containing the specified CoreGraphics vector structure.
- [`init(CGRect:)`](init(cgrect_)~cbee26.md) — Creates a new value object containing the specified CoreGraphics rectangle structure.
- [`init(CGAffineTransform:)`](init(cgaffinetransform_)~653484.md) — Creates a new value object containing the specified CoreGraphics affine transform structure.
- [`cgPointValue`](cgpointvalue.md) — Returns the CoreGraphics point structure representation of the value.
- [`cgVectorValue`](cgvectorvalue.md) — Returns the CoreGraphics vector structure representation of the value.
- [`cgSizeValue`](cgsizevalue.md) — Returns the CoreGraphics size structure representation of the value.
- [`cgRectValue`](cgrectvalue.md) — Returns the CoreGraphics rectangle structure representation of the value.
- [`cgAffineTransformValue`](cgaffinetransformvalue.md) — Returns the CoreGraphics affine transform representation of the value.
