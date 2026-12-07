---
title: "AffineTransform"
path: /documentation/foundation/affinetransform
url: https://developer.apple.com/documentation/foundation/affinetransform
kind: struct
module: Foundation
platforms: "macOS 10.10+"
---

# AffineTransform

*Structure*

A graphics coordinate transformation.

**Availability:** macOS 10.10+

```swift
struct AffineTransform
```

## Topics

### Creating Transforms

- [`init()`](affinetransform/init().md) — Creates an affine transformation matrix with identity values.
- [`init(rotationByDegrees:)`](affinetransform/init(rotationbydegrees_)~3b5a61.md) — Creates an affine transformation matrix from a rotation angle.
- [`init(rotationByRadians:)`](affinetransform/init(rotationbyradians_)~144ef8.md) — Creates an affine transformation matrix from a rotation angle.
- [`init(scale:)`](affinetransform/init(scale_)~3a9814.md) — Creates an affine transformation matrix from scaling a single value.
- [`init(scaleByX:byY:)`](affinetransform/init(scalebyx_byy_)~4c3ede.md) — Creates an affine transformation matrix from scaling values.
- [`init(translationByX:byY:)`](affinetransform/init(translationbyx_byy_)~ef596e.md) — Creates an affine transformation matrix from translation values.
- [`init(m11:m12:m21:m22:tX:tY:)`](affinetransform/init(m11_m12_m21_m22_tx_ty_)~42d765.md) — Creates an affine transformation.

### Getting the Identity Transform

- [`identity`](affinetransform/identity.md) — An identity affine transformation matrix.

### Accumulating Tranformations

- [`rotate(byDegrees:)`](affinetransform/rotate(bydegrees_)~66dd03.md) — Mutates an affine transformation matrix to apply a rotation.
- [`rotate(byRadians:)`](affinetransform/rotate(byradians_)~64a0c1.md) — Mutates an affine transformation matrix to apply a rotation.
- [`scale(_:)`](affinetransform/scale(__)~b359c4.md) — Mutates an affine transformation matrix to apply scaling in both x and y dimensions.
- [`scale(x:y:)`](affinetransform/scale(x_y_)~670d9e.md) — Mutates an affine transformation matrix to apply scaling in each of the x and y dimensions.
- [`translate(x:y:)`](affinetransform/translate(x_y_)~ec42e6.md) — Mutates an affine transformation matrix to perform the specified translation.
- [`append(_:)`](affinetransform/append(__)~1fd0af.md) — Mutates an affine transformation by appending another affine transform.
- [`prepend(_:)`](affinetransform/prepend(__)~8a1964.md) — Mutates an affine transformation by prepending another affine transform.
- [`invert()`](affinetransform/invert().md) — Inverts the transformation matrix, if possible.
- [`inverted()`](affinetransform/inverted().md) — Returns an inverted version of the matrix, if possible, or nil if not.

### Transforming Data and Objects

- [`transform(_:)`](affinetransform/transform(__)-1ozpp~4cb352.md) — Applies the affine transform to the specified point.
- [`transform(_:)`](affinetransform/transform(__)-6fze6~2b7799.md) — Applies the affine transform to the specified size.

### Accessing the Transformation Matrix

- [`m11`](affinetransform/m11.md) — An element of the transform matrix that contributes scaling, rotation, and shear.
- [`m12`](affinetransform/m12.md) — An element of the transform matrix that contributes scaling, rotation, and shear.
- [`m21`](affinetransform/m21.md) — An element of the transform matrix that contributes scaling, rotation, and shear.
- [`m22`](affinetransform/m22.md) — An element of the transform matrix that contributes scaling, rotation, and shear.
- [`tX`](affinetransform/tx.md) — An element of the transform matrix that contributes translation.
- [`tY`](affinetransform/ty.md) — An element of the transform matrix that contributes translation.

### Using Reference Types

- [`NSAffineTransform`](nsaffinetransform.md) — A graphics coordinate transformation.

## Relationships

### Conforms To

- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Decodable`](../swift/decodable.md) — A type that can decode itself from an external representation.
- [`Encodable`](../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`ReferenceConvertible`](referenceconvertible.md) — A decoration applied to types that are backed by a Foundation reference type.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Geometry

- [`CGFloat`](../corefoundation/cgfloat-swift.struct.md) — The basic type for floating-point scalar values in Core Graphics and related frameworks.
- [`NSPoint`](nspoint.md) — A point in a Cartesian coordinate system.
- [`NSSize`](nssize.md) — A two-dimensional size.
- [`NSRect`](nsrect.md) — A rectangle.
- [`NSEdgeInsets`](nsedgeinsets.md) — A description of the distance between the edges of two rectangles.
