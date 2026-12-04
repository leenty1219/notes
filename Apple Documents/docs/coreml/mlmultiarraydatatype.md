---
title: "MLMultiArrayDataType"
path: /documentation/coreml/mlmultiarraydatatype
url: https://developer.apple.com/documentation/coreml/mlmultiarraydatatype
kind: enum
module: Core ML
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+"
---

# MLMultiArrayDataType

*Enumeration*

Constants that define the underlying element types a multiarray can store.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+

```swift
enum MLMultiArrayDataType
```

## Overview

All elements of an [`MLMultiArray`](mlmultiarray.md) instance must be of the same type and must be defined in [`MLMultiArrayDataType`](mlmultiarraydatatype.md).

## Topics

### Multiarray data types

- [`MLMultiArrayDataType.int8`](mlmultiarraydatatype/int8.md)
- [`MLMultiArrayDataType.int32`](mlmultiarraydatatype/int32.md) — Designates the multiarray’s elements as 32-bit integers.
- [`MLMultiArrayDataType.float16`](mlmultiarraydatatype/float16.md) — Designates the multiarray’s elements as 16-bit floats.
- [`MLMultiArrayDataType.float32`](mlmultiarraydatatype/float32.md) — Designates the multiarray’s elements as 32-bit floats.
- [`MLMultiArrayDataType.double`](mlmultiarraydatatype/double.md) — Designates the multiarray’s elements as doubles.
- [`float`](mlmultiarraydatatype/float.md) — Designates the multiarray’s elements as floats.
- [`float64`](mlmultiarraydatatype/float64.md) — Designates the multiarray’s elements as 64-bit floats.

### Creating a multiarray data type

- [`init(rawValue:)`](mlmultiarraydatatype/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Creating a multiarray

- [`init(_:)`](mlmultiarray/init(__)~00a2b9.md) — An MLMultiArray constructed with the FixedWidthInteger elements of the collection converted to Int32.
- [`init(shape:dataType:)`](mlmultiarray/init(shape_datatype_)~9df7a6.md) — Creates a multidimensional array with a shape and type.
- [`init(shape:dataType:strides:)`](mlmultiarray/init(shape_datatype_strides_)~91d871.md) — Creates the object with specified strides.
- [`init(dataPointer:shape:dataType:strides:deallocator:)`](mlmultiarray/init(datapointer_shape_datatype_strides_deallocator_)~7b20f8.md) — Creates a multiarray from a data pointer.
- [`init(byConcatenatingMultiArrays:alongAxis:dataType:)`](mlmultiarray/init(byconcatenatingmultiarrays_alongaxis_datatype_)~32da3e.md) — Merges an array of multiarrays into one multiarray along an axis.
- [`init(pixelBuffer:shape:)`](mlmultiarray/init(pixelbuffer_shape_)~9c58cb.md) — Creates a multiarray sharing the surface of a pixel buffer.
