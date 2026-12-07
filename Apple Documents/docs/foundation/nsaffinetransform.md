---
title: "NSAffineTransform"
path: /documentation/foundation/nsaffinetransform
url: https://developer.apple.com/documentation/foundation/nsaffinetransform
kind: class
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# NSAffineTransform

*Class*

A graphics coordinate transformation.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
class NSAffineTransform
```

## Overview

In Swift, this object bridges to [`AffineTransform`](affinetransform.md); use [`NSAffineTransform`](nsaffinetransform.md) when you need reference semantics or other Foundation-specific behavior.

A transformation specifies how points in one coordinate system are transformed to points in another coordinate system. An affine transformation is a special type of transformation that preserves parallel lines in a path but does not necessarily preserve lengths or angles. Scaling, rotation, and translation are the most commonly used manipulations supported by affine transforms, but shearing is also possible.

> **Note**
>
>  In OS X 10.3 and earlier the [`NSAffineTransform`](nsaffinetransform.md) class was declared and implemented entirely in the Application Kit framework. As of macOS 10.4 the [`NSAffineTransform`](nsaffinetransform.md) class has been split across the Foundation and Application Kit frameworks.

Methods for applying affine transformations to the current graphics context and a method for applying an affine transformation to an [`NSBezierPath`](../appkit/nsbezierpath.md) object are described in NSAffineTransform Additions Reference in the Application Kit.

> **Important**
>
>  The Swift overlay to the Foundation framework provides the [`AffineTransform`](affinetransform.md) structure, which bridges to the [`NSAffineTransform`](nsaffinetransform.md) class. For more information about value types, see [Working with Foundation Types](../swift/working-with-foundation-types.md).

## Topics

### Creating an Affine Transform

- [`init()`](nsaffinetransform/init().md) — Initializes an affine transform matrix to the identity matrix.
- [`init(transform:)`](nsaffinetransform/init(transform_)~b868c1.md) — Initializes the receiver’s matrix using another transform object.

### Accumulating Transformations

- [`rotate(byDegrees:)`](nsaffinetransform/rotate(bydegrees_)~66dd03.md) — Applies a rotation factor (measured in degrees) to the receiver’s transformation matrix.
- [`rotate(byRadians:)`](nsaffinetransform/rotate(byradians_)~64a0c1.md) — Applies a rotation factor (measured in radians) to the receiver’s transformation matrix.
- [`scale(by:)`](nsaffinetransform/scale(by_)~fc3b25.md) — Applies the specified scaling factor along both x and y axes to the receiver’s transformation matrix.
- [`scaleX(by:yBy:)`](nsaffinetransform/scalex(by_yby_)~ee3b7c.md) — Applies scaling factors to each axis of the receiver’s transformation matrix.
- [`translateX(by:yBy:)`](nsaffinetransform/translatex(by_yby_)~936e19.md) — Applies the specified translation factors to the receiver’s transformation matrix.
- [`append(_:)`](nsaffinetransform/append(__)~1fd0af.md) — Appends the specified matrix to the receiver’s matrix.
- [`prepend(_:)`](nsaffinetransform/prepend(__)~8a1964.md) — Prepends the specified matrix to the receiver’s matrix.
- [`invert()`](nsaffinetransform/invert().md) — Replaces the receiver’s matrix with its inverse matrix.

### Transforming Data and Objects

- [`transform(_:)`](nsaffinetransform/transform(__)-41p16~182022.md) — Applies the receiver’s transform to the specified point and returns the result.
- [`transform(_:)`](nsaffinetransform/transform(__)-5r6ol~62e77e.md) — Applies the receiver’s transform to the specified size and returns the results.
- [`transform(_:)`](nsaffinetransform/transform(__)-6z1xo~eac2fd.md) — Creates and returns a new Bézier path object with each point in the given path transformed by the receiver.

### Accessing the Transformation Matrix

- [`transformStruct`](nsaffinetransform/transformstruct.md) — The matrix coefficients stored as the transformation matrix.
- [`NSAffineTransformStruct`](nsaffinetransformstruct.md) — A structure that defines the three-by-three matrix that performs an affine transform between two coordinate systems.

### Setting and Building the Current Transformation Matrix

- [`set()`](nsaffinetransform/set().md) — Sets the current transformation matrix to the receiver’s transformation matrix.
- [`concat()`](nsaffinetransform/concat().md) — Appends the receiver’s matrix to the current transformation matrix stored in the current graphics context, replacing the current transformation matrix with the result.

### Initializers

- [`init(coder:)`](nsaffinetransform/init(coder_)~4dd5ba.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.
