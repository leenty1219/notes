---
title: "NSAffineTransformStruct"
path: /documentation/foundation/nsaffinetransformstruct
url: https://developer.apple.com/documentation/foundation/nsaffinetransformstruct
kind: struct
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# NSAffineTransformStruct

*Structure*

A structure that defines the three-by-three matrix that performs an affine transform between two coordinate systems.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
struct NSAffineTransformStruct
```

## Overview

For more details, see [Cocoa Drawing Guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/CocoaDrawingGuide/Introduction/Introduction.html#//apple_ref/doc/uid/TP40003290).

## Topics

### Initializers

- [`init()`](nsaffinetransformstruct/init().md) — Initializes a zero-filled transformation matrix.
- [`init(m11:m12:m21:m22:tX:tY:)`](nsaffinetransformstruct/init(m11_m12_m21_m22_tx_ty_)~42d765.md)

### Instance Properties

- [`m11`](nsaffinetransformstruct/m11.md) — An element of the transform matrix that contributes scaling, rotation, and shear.
- [`m12`](nsaffinetransformstruct/m12.md) — An element of the transform matrix that contributes scaling, rotation, and shear.
- [`m21`](nsaffinetransformstruct/m21.md) — An element of the transform matrix that contributes scaling, rotation, and shear.
- [`m22`](nsaffinetransformstruct/m22.md) — An element of the transform matrix that contributes scaling, rotation, and shear.
- [`tX`](nsaffinetransformstruct/tx.md) — An element of the transform matrix that contributes translation.
- [`tY`](nsaffinetransformstruct/ty.md) — An element of the transform matrix that contributes translation.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Accessing the Transformation Matrix

- [`transformStruct`](nsaffinetransform/transformstruct.md) — The matrix coefficients stored as the transformation matrix.
