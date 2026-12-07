---
title: "MLShapedArrayProtocol"
path: /documentation/coreml/mlshapedarrayprotocol
url: https://developer.apple.com/documentation/coreml/mlshapedarrayprotocol
kind: protocol
module: Core ML
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# MLShapedArrayProtocol

*Protocol*

An interface that defines a shaped array type.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
protocol MLShapedArrayProtocol<Scalar> : ExpressibleByArrayLiteral, MutableCollection, RandomAccessCollection where Self.Index == Int
```

## Topics

### Creating a shaped array type

- [`init(scalars:shape:)`](mlshapedarrayprotocol/init(scalars_shape_)~f3f363.md) — Creates a shaped array type from an array of values.
- [`init(repeating:shape:)`](mlshapedarrayprotocol/init(repeating_shape_)~775372.md) — Creates a shaped array type that initializes every element to the same value.
- [`init(identityMatrixOfSize:)`](mlshapedarrayprotocol/init(identitymatrixofsize_)~c8e32b.md) — Initialize as an identity matrix.
- [`init(randomScalarsIn:shape:)`](mlshapedarrayprotocol/init(randomscalarsin_shape_)~415905.md) — Initialize the shaped array with random scalar values.
- [`init(bytesNoCopy:shape:deallocator:)`](mlshapedarrayprotocol/init(bytesnocopy_shape_deallocator_)~e3a1e4.md) — Creates a shaped array type from a data pointer.
- [`init(bytesNoCopy:shape:strides:deallocator:)`](mlshapedarrayprotocol/init(bytesnocopy_shape_strides_deallocator_)~a5c987.md) — Creates a shaped array type from a data pointer with memory strides.
- [`init(unsafeUninitializedShape:initializingWith:)`](mlshapedarrayprotocol/init(unsafeuninitializedshape_initializingwith_)~0c9e84.md) — Creates a shaped array type from a shape and a closure that initializes its memory.

### Creating a shaped array type from another type

- [`init(_:)`](mlshapedarrayprotocol/init(__)~00a2b9.md) — Creates a shaped array type from a multiarray.
- [`init(converting:)`](mlshapedarrayprotocol/init(converting_)~76f787.md) — Initialize by converting a MLMultiArray of different scalar type.

### Inspecting a shaped array type

- [`shape`](mlshapedarrayprotocol/shape.md) — An integer array in which each element represents the size of the corresponding dimension.
- [`strides`](mlshapedarrayprotocol/strides.md) — An integer array in which each element is the number of memory locations that spans the length of the corresponding dimension.
- [`count`](mlshapedarrayprotocol/count.md) — The number of elements in the shaped array’s first dimension.
- [`isScalar`](mlshapedarrayprotocol/isscalar.md) — A Boolean value that indicates whether the shaped array lacks a shape.
- [`scalarCount`](mlshapedarrayprotocol/scalarcount.md) — The total number of elements in the shaped array type.
- [`scalar`](mlshapedarrayprotocol/scalar-swift.property.md) — A computed property that returns the first element when the shape isn’t empty, or sets the shaped array’s underlying scalar type.
- [`scalars`](mlshapedarrayprotocol/scalars.md) — A computed property that generates a linear array that contains every element, or assigns the elements of an array to the shaped array’s elements.
- [`withUnsafeShapedBufferPointer(_:)`](mlshapedarrayprotocol/withunsafeshapedbufferpointer(__)~ab3f67.md) — Provides read-only access of the shaped array’s underlying memory to a closure.

### Accessing elements

- [`subscript(scalarAt:)`](mlshapedarrayprotocol/subscript(scalarat_)~cae12e.md) — Accesses an element and a multidimensional location.
- [`subscript(_:)`](mlshapedarrayprotocol/subscript(__)~a99b68.md) — A slice of the shaped array for the selected leading axes.

### Modifying a shaped array type

- [`fill(with:)`](mlshapedarrayprotocol/fill(with_)~abb141.md) — Fills the array with a value.
- [`withUnsafeMutableShapedBufferPointer(_:)`](mlshapedarrayprotocol/withunsafemutableshapedbufferpointer(__)~fc1d31.md) — Provides read-write access of the shaped array’s underlying memory to a closure.

### Supporting types

- [`Scalar`](mlshapedarrayprotocol/scalar-swift.associatedtype.md) — Represents the underlying scalar type of the shaped array type.
- [`MLShapedArraySlice`](mlshapedarrayslice.md) — A multidimensional subset of elements from a shaped array type.
- [`MLShapedArrayScalar`](mlshapedarrayscalar.md) — A type that associates a scalar with a shaped array.
- [`MLShapedArrayRangeExpression`](mlshapedarrayrangeexpression.md) — An interface for a range expression, which you typically use with subscripts of shaped array types.

## Relationships

### Inherits From

- [`BidirectionalCollection`](../swift/bidirectionalcollection.md) — A collection that supports backward as well as forward traversal.
- [`Collection`](../swift/collection.md) — A sequence whose elements can be traversed multiple times, nondestructively, and accessed by an indexed subscript.
- [`ExpressibleByArrayLiteral`](../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`MutableCollection`](../swift/mutablecollection.md) — A collection that supports subscript assignment.
- [`RandomAccessCollection`](../swift/randomaccesscollection.md) — A collection that supports efficient random-access index traversal.
- [`Sequence`](../swift/sequence.md) — A type that provides sequential, iterated access to its elements.

### Conforming Types

- [`MLShapedArray`](mlshapedarray.md) — A machine learning collection type that stores scalar values in a multidimensional array.
- [`MLShapedArraySlice`](mlshapedarrayslice.md) — A multidimensional subset of elements from a shaped array type.

## See Also

### Supporting types

- [`MLFeatureType`](mlfeaturetype.md) — The possible types for feature values, input features, and output features.
- [`MLShapedArray`](mlshapedarray.md) — A machine learning collection type that stores scalar values in a multidimensional array.
- [`MLMultiArray`](mlmultiarray.md) — A machine learning collection type that stores numeric values in an array with multiple dimensions.
- [`MLSequence`](mlsequence.md) — A machine learning collection type that stores a series of strings or integers.
