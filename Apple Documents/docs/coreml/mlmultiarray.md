---
title: "MLMultiArray"
path: /documentation/coreml/mlmultiarray
url: https://developer.apple.com/documentation/coreml/mlmultiarray
kind: class
module: Core ML
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+"
---

# MLMultiArray

*Class*

A machine learning collection type that stores numeric values in an array with multiple dimensions.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+

```swift
class MLMultiArray
```

## Mentioned in

- [Making Predictions with a Sequence of Inputs](making-predictions-with-a-sequence-of-inputs.md)

## Overview

A multidimensional array, or *multiarray*, is one of the underlying types of an `MLFeatureValue` that stores numeric values in multiple dimensions. All elements in an [`MLMultiArray`](mlmultiarray.md) instance are one of the same type, and one of the types that [`MLMultiArrayDataType`](mlmultiarraydatatype.md) defines:

- **[`MLMultiArrayDataType.int32`](mlmultiarraydatatype/int32.md)**: 32-bit integer
- **[`MLMultiArrayDataType.float16`](mlmultiarraydatatype/float16.md)**: 16-bit floating point number
- **[`MLMultiArrayDataType.float32`](mlmultiarraydatatype/float32.md)**: 32-bit floating point number (also known as [`float`](mlmultiarraydatatype/float.md))
- **[`float64`](mlmultiarraydatatype/float64.md)**: 64-bit floating point number (also known as `double` in Swift or `MLMultiArrayDataTypeDouble` in Objective-C)

Each dimension in a multiarray is typically significant or meaningful. For example, a model could have an input that accepts images as a multiarray of pixels with three dimensions, C x H x W. The first dimension, *C*,_ _represents the number of color channels, and the second and third dimensions, *H* and *W*, represent the image’s height and width, respectively. The number of dimensions and size of each dimension define the multiarray’s *shape*.

> **Note**
>
>  Some models use a one-dimensional multiarray for an input or output. This type of multiarray is conceptually identical to a conventional array.

The [`shape`](mlmultiarray/shape.md) property is an integer array that has an element for each dimension in the multiarray. Each element in [`shape`](mlmultiarray/shape.md) defines the size of the corresponding dimension. To inspect the shape and constraints of a model’s multiarray input or output feature:

1. Access the model’s [`modelDescription`](mlmodel/modeldescription.md) property.
2. Find the multiarray input or output feature in the model description’s [`inputDescriptionsByName`](mlmodeldescription/inputdescriptionsbyname.md) or [`outputDescriptionsByName`](mlmodeldescription/outputdescriptionsbyname.md) property, respectively.
3. Access the feature description’s [`multiArrayConstraint`](mlfeaturedescription/multiarrayconstraint.md) property.
4. Inspect the multiarray constraint’s [`shape`](mlmultiarrayconstraint/shape.md) and [`shapeConstraint`](mlmultiarrayconstraint/shapeconstraint.md).

## Topics

### Creating a multiarray

- [`init(_:)`](mlmultiarray/init(__)~00a2b9.md) — An MLMultiArray constructed with the FixedWidthInteger elements of the collection converted to Int32.
- [`init(shape:dataType:)`](mlmultiarray/init(shape_datatype_)~9df7a6.md) — Creates a multidimensional array with a shape and type.
- [`init(shape:dataType:strides:)`](mlmultiarray/init(shape_datatype_strides_)~91d871.md) — Creates the object with specified strides.
- [`init(dataPointer:shape:dataType:strides:deallocator:)`](mlmultiarray/init(datapointer_shape_datatype_strides_deallocator_)~7b20f8.md) — Creates a multiarray from a data pointer.
- [`init(byConcatenatingMultiArrays:alongAxis:dataType:)`](mlmultiarray/init(byconcatenatingmultiarrays_alongaxis_datatype_)~32da3e.md) — Merges an array of multiarrays into one multiarray along an axis.
- [`init(pixelBuffer:shape:)`](mlmultiarray/init(pixelbuffer_shape_)~9c58cb.md) — Creates a multiarray sharing the surface of a pixel buffer.
- [`MLMultiArrayDataType`](mlmultiarraydatatype.md) — Constants that define the underlying element types a multiarray can store.

### Inspecting a multiarray

- [`count`](mlmultiarray/count.md) — The total number of elements in the multiarray.
- [`dataType`](mlmultiarray/datatype.md) — The underlying type of the multiarray.
- [`shape`](mlmultiarray/shape.md) — The multiarray’s multidimensional shape as a number array in which each element’s value is the size of the corresponding dimension.
- [`strides`](mlmultiarray/strides.md) — A number array in which each element is the number of memory locations that span the length of the corresponding dimension.

### Transfering the contents

- [`transfer(to:)`](mlmultiarray/transfer(to_)~7c3dd9.md) — Transfer the contents to the destination multi-array.

### Providing buffer access

- [`withUnsafeBufferPointer(ofType:_:)`](mlmultiarray/withunsafebufferpointer(oftype___)~9923a8.md) — Calls a given closure with a raw pointer to the multiarray’s storage.
- [`withUnsafeBytes(_:)`](mlmultiarray/withunsafebytes(__)~c8e1c9.md) — Calls a given closure with a raw pointer to the multiarray’s storage.
- [`withUnsafeMutableBufferPointer(ofType:_:)`](mlmultiarray/withunsafemutablebufferpointer(oftype___)~b04fe3.md) — Calls a given closure with a raw pointer to the multiarray’s mutable storage.
- [`withUnsafeMutableBytes(_:)`](mlmultiarray/withunsafemutablebytes(__)~aa7e43.md) — Calls a given closure with a raw pointer to the multiarray’s mutable storage.

### Accessing a multiarray’s elements

- [`subscript(_:)`](mlmultiarray/subscript(__)~a99b68.md)
- [`pixelBuffer`](mlmultiarray/pixelbuffer.md) — A reference to the multiarray’s underlying pixel buffer.
- [`dataPointer`](mlmultiarray/datapointer.md) — A pointer to the multiarray’s underlying memory. *(deprecated)*

### Initializers

- [`init(coder:)`](mlmultiarray/init(coder_)~4dd5ba.md)
- [`init(concatenating:axis:dataType:)`](mlmultiarray/init(concatenating_axis_datatype_)~d04a73.md) — Concatenate MLMultiArrays to form a new MLMultiArray.

### Default Implementations

- [MLMultiArray Implementations](mlmultiarray/mlmultiarray-implementations.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.

## See Also

### Supporting types

- [`MLFeatureType`](mlfeaturetype.md) — The possible types for feature values, input features, and output features.
- [`MLShapedArray`](mlshapedarray.md) — A machine learning collection type that stores scalar values in a multidimensional array.
- [`MLShapedArrayProtocol`](mlshapedarrayprotocol.md) — An interface that defines a shaped array type.
- [`MLSequence`](mlsequence.md) — A machine learning collection type that stores a series of strings or integers.
