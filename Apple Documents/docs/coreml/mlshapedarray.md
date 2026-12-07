---
title: "MLShapedArray"
path: /documentation/coreml/mlshapedarray
url: https://developer.apple.com/documentation/coreml/mlshapedarray
kind: struct
module: Core ML
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# MLShapedArray

*Structure*

A machine learning collection type that stores scalar values in a multidimensional array.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
struct MLShapedArray<Scalar> where Scalar : MLShapedArrayScalar
```

## Overview

A shaped array is a multidimensional array type that’s the Swift counterpart to [`MLMultiArray`](mlmultiarray.md). [`MLShapedArray`](mlshapedarray.md) is one of the underlying types of `MLFeatureValue` that stores scalar values. You can convert a shaped array to an [`MLMultiArray`](mlmultiarray.md) with its [`init(_:)`](mlmultiarray/init(__)-wk41~2dc931.md) initializer, and convert back to a shaped array with its [`init(_:)`](mlshapedarray/init(__)~00a2b9.md) initializer. All elements in an [`MLShapedArray`](mlshapedarray.md) are of the same type, and that type must conform to [`MLShapedArrayScalar`](mlshapedarrayscalar.md):

- [`Int32`](../swift/int32.md)
- [`Float`](../swift/float.md)
- [`Double`](../swift/double.md)

Each dimension in a shaped array is typically significant or meaningful. For example, a model could have an input that accepts images as a three-dimensional array of pixels, C x H x W. The first dimension, *C*,_ _represents the number of color channels, and the second and third dimensions, *H* and *W*, represent the image’s height and width, respectively. The number of dimensions and size of each dimension define the shaped array’s *shape*.

> **Note**
>
>  Some models use a one-dimensional multiarray for an input or output. This type of shaped array is conceptually identical to a conventional [`Array`](../swift/array.md).

A shaped array’s [`shape`](mlmultiarray/shape.md) property is an integer array in which each element defines the size of the corresponding dimension. To inspect the shape and constraints of a model’s multiarray input or output feature:

1. Access the model’s [`modelDescription`](mlmodel/modeldescription.md) property.
2. Find the multiarray input or output feature in the model description’s [`inputDescriptionsByName`](mlmodeldescription/inputdescriptionsbyname.md) or [`outputDescriptionsByName`](mlmodeldescription/outputdescriptionsbyname.md) property, respectively.
3. Access the feature description’s [`multiArrayConstraint`](mlfeaturedescription/multiarrayconstraint.md) property.
4. Inspect the multiarray constraint’s [`shape`](mlmultiarrayconstraint/shape.md) and [`shapeConstraint`](mlmultiarrayconstraint/shapeconstraint.md).

## Topics

### Creating a shaped array

- [`init(scalar:)`](mlshapedarray/init(scalar_)~65c6e4.md) — Creates a shaped array with exactly one value and zero dimensions.
- [`init(scalars:shape:)`](mlshapedarray/init(scalars_shape_)~f3f363.md) — Initialize with a sequence and the shape.
- [`init(mutating:shape:)`](mlshapedarray/init(mutating_shape_)~ffaf6a.md) — Creates a new `MLShapedArray` using a pixel buffer as the backing storage.

### Creating a shaped array from another type

- [`init(_:)`](mlshapedarray/init(__)~00a2b9.md)
- [`init(concatenating:alongAxis:)`](mlshapedarray/init(concatenating_alongaxis_)~58c009.md) — Merges a sequence of shaped arrays into one shaped array along an axis.

### Creating a shaped array with pointers to memory

- [`init(unsafeUninitializedShape:initializingWith:)`](mlshapedarray/init(unsafeuninitializedshape_initializingwith_)~0c9e84.md) — Creates a shaped array from a shape and a closure that initializes its memory.

### Creating a shaped array from data

- [`init(data:shape:)`](mlshapedarray/init(data_shape_)~01f314.md) — Creates a shaped array from a block of data and a shape.
- [`init(data:shape:strides:)`](mlshapedarray/init(data_shape_strides_)~078ed0.md) — Creates a shaped array from a block of data, a shape, and strides.

### Shaping the array

- [`changingLayout(to:)`](mlshapedarray/changinglayout(to_)~1115d9.md) — Returns a copy with the specified buffer layout.
- [`expandingShape(at:)`](mlshapedarray/expandingshape(at_)~fc778c.md) — Returns a new shaped array with expanded dimensions.
- [`reshaped(to:)`](mlshapedarray/reshaped(to_)~a2d933.md) — Returns a new reshaped shaped array.
- [`squeezingShape()`](mlshapedarray/squeezingshape().md) — Returns a new squeezed shaped array.
- [`transposed()`](mlshapedarray/transposed().md) — Returns a new transposed shaped array.
- [`transposed(permutation:)`](mlshapedarray/transposed(permutation_)~148432.md) — Returns a transposed shaped array using a custom permutation.

### Reading and writing the pixel buffer

- [`withMutablePixelBufferIfAvailable(_:)`](mlshapedarray/withmutablepixelbufferifavailable(__)~29dc14.md) — Writes to the underlying pixel buffer.
- [`withPixelBufferIfAvailable(_:)`](mlshapedarray/withpixelbufferifavailable(__)~f73b5d.md) — Reads the underlying pixel buffer.

### Modifying a shaped array

- [`withUnsafeMutableShapedBufferPointer(using:_:)`](mlshapedarray/withunsafemutableshapedbufferpointer(using___)~f79252.md) — Calls the given closure with a pointer to the array’s mutable storage that has a specified buffer layout.

### Encoding and decoding

- [`init(from:)`](mlshapedarray/init(from_)~ac2c58.md) — Creates a shaped array from a decoder.
- [`encode(to:)`](mlshapedarray/encode(to_)~8c7f99.md) — Encode a shaped array.

### Default Implementations

- [CustomStringConvertible Implementations](mlshapedarray/customstringconvertible-implementations.md)
- [Decodable Implementations](mlshapedarray/decodable-implementations.md)
- [Encodable Implementations](mlshapedarray/encodable-implementations.md)

## Relationships

### Conforms To

- [`BidirectionalCollection`](../swift/bidirectionalcollection.md) — A collection that supports backward as well as forward traversal.
- [`Collection`](../swift/collection.md) — A sequence whose elements can be traversed multiple times, nondestructively, and accessed by an indexed subscript.
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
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

- [`MLFeatureType`](mlfeaturetype.md) — The possible types for feature values, input features, and output features.
- [`MLShapedArrayProtocol`](mlshapedarrayprotocol.md) — An interface that defines a shaped array type.
- [`MLMultiArray`](mlmultiarray.md) — A machine learning collection type that stores numeric values in an array with multiple dimensions.
- [`MLSequence`](mlsequence.md) — A machine learning collection type that stores a series of strings or integers.
