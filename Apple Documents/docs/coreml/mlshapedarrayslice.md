---
title: "MLShapedArraySlice"
path: /documentation/coreml/mlshapedarrayslice
url: https://developer.apple.com/documentation/coreml/mlshapedarrayslice
kind: struct
module: Core ML
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# MLShapedArraySlice

*Structure*

A multidimensional subset of elements from a shaped array type.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
struct MLShapedArraySlice<Scalar> where Scalar : MLShapedArrayScalar
```

## Topics

### Creating a shaped array slice

- [`init(scalar:)`](mlshapedarrayslice/init(scalar_)~65c6e4.md) — Creates a shaped array slice with exactly one value and zero dimensions.
- [`init(scalars:shape:)`](mlshapedarrayslice/init(scalars_shape_)~f3f363.md) — Initialize with a sequence and the shape.
- [`init(mutating:shape:)`](mlshapedarrayslice/init(mutating_shape_)~ffaf6a.md) — Creates a new `MLShapedArraySlice` using a pixel buffer as the backing storage.

### Creating a shaped array slice from another type

- [`init(_:)`](mlshapedarrayslice/init(__)~00a2b9.md) — Creates a new MLShapedArraySlice using a `MLMultiArray` as a backing storage.
- [`init(concatenating:alongAxis:)`](mlshapedarrayslice/init(concatenating_alongaxis_)~58c009.md) — Merges a sequence of shaped arrays into one shaped array along an axis.

### Creating a shaped array slice with pointers to memory

- [`init(unsafeUninitializedShape:initializingWith:)`](mlshapedarrayslice/init(unsafeuninitializedshape_initializingwith_)~0c9e84.md) — Creates a shaped array slice from a shape and a closure that initializes its memory.

### Creating a shaped array slice with data

- [`init(data:shape:)`](mlshapedarrayslice/init(data_shape_)~01f314.md) — Creates a shaped array with a defined data and shape.
- [`init(data:shape:strides:)`](mlshapedarrayslice/init(data_shape_strides_)~078ed0.md) — Creates a shaped array with defined data, shape, and strides.

### Shaping the array slice

- [`changingLayout(to:)`](mlshapedarrayslice/changinglayout(to_)~1115d9.md) — Returns a copy with the specified buffer layout.
- [`expandingShape(at:)`](mlshapedarrayslice/expandingshape(at_)~fc778c.md) — Returns a new shaped array with expanded dimensions
- [`reshaped(to:)`](mlshapedarrayslice/reshaped(to_)~a2d933.md) — Returns a new reshaped shaped array.
- [`squeezingShape()`](mlshapedarrayslice/squeezingshape().md) — Returns a new squeezed shaped array.
- [`transposed()`](mlshapedarrayslice/transposed().md) — Returns a new transposed shaped array
- [`transposed(permutation:)`](mlshapedarrayslice/transposed(permutation_)~148432.md) — Returns a new transposed shaped array using a custom permutation.

### Modifying a shaped array type

- [`withUnsafeMutableShapedBufferPointer(using:_:)`](mlshapedarrayslice/withunsafemutableshapedbufferpointer(using___)~f79252.md) — Calls the given closure with a pointer to the array’s mutable storage that has a specified buffer layout.

### Encoding and decoding an array slice

- [`init(from:)`](mlshapedarrayslice/init(from_)~ac2c58.md) — Creates an array slice from the passed decoder.
- [`encode(to:)`](mlshapedarrayslice/encode(to_)~8c7f99.md) — Encodes the array slice.

### Default Implementations

- [Decodable Implementations](mlshapedarrayslice/decodable-implementations.md)
- [Encodable Implementations](mlshapedarrayslice/encodable-implementations.md)

## Relationships

### Conforms To

- [`BidirectionalCollection`](../swift/bidirectionalcollection.md) — A collection that supports backward as well as forward traversal.
- [`Collection`](../swift/collection.md) — A sequence whose elements can be traversed multiple times, nondestructively, and accessed by an indexed subscript.
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Decodable`](../swift/decodable.md) — A type that can decode itself from an external representation.
- [`Encodable`](../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`ExpressibleByArrayLiteral`](../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`MLShapedArrayProtocol`](mlshapedarrayprotocol.md) — An interface that defines a shaped array type.
- [`MutableCollection`](../swift/mutablecollection.md) — A collection that supports subscript assignment.
- [`RandomAccessCollection`](../swift/randomaccesscollection.md) — A collection that supports efficient random-access index traversal.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`Sequence`](../swift/sequence.md) — A type that provides sequential, iterated access to its elements.

## See Also

### Supporting types

- [`Scalar`](mlshapedarrayprotocol/scalar-swift.associatedtype.md) — Represents the underlying scalar type of the shaped array type.
- [`MLShapedArrayScalar`](mlshapedarrayscalar.md) — A type that associates a scalar with a shaped array.
- [`MLShapedArrayRangeExpression`](mlshapedarrayrangeexpression.md) — An interface for a range expression, which you typically use with subscripts of shaped array types.
