---
title: "init(byConcatenatingMultiArrays:alongAxis:dataType:)"
path: /documentation/coreml/mlmultiarray/init(byconcatenatingmultiarrays:alongaxis:datatype:)
url: https://developer.apple.com/documentation/coreml/mlmultiarray/init(byconcatenatingmultiarrays:alongaxis:datatype:)
kind: init
module: Core ML
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+, watchOS 7.0+"
---

# init(byConcatenatingMultiArrays:alongAxis:dataType:)

*Initializer*

Merges an array of multiarrays into one multiarray along an axis.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+, watchOS 7.0+

```swift
convenience init(byConcatenatingMultiArrays multiArrays: [MLMultiArray], alongAxis axis: Int, dataType: MLMultiArrayDataType)
```

## Parameters

- `multiArrays`: An [`MLMultiArray`](../mlmultiarray.md) array.
- `axis`: A zero-based axis number the instances in `multiArray` merge along.
- `dataType`: An [`MLMultiArrayDataType`](../mlmultiarraydatatype.md) instance that represents the underlying type of all the instances in `multiArrays`.

## Discussion

All multiarray instances in `multiArrays` must have:

- The same data type
- The same number of dimensions
- The same size for each corresponding dimension, except for the concatenation axis

For example, this code concatenates two multiarrays along their first dimension:

```swift
let multiarray1 = try MLMultiArray(shape: [1, 5, 7], dataType: .int32)
let multiarray2 = try MLMultiArray(shape: [2, 5, 7], dataType: .int32)

// Merge the two multiarrays along the first dimension.
let multiArray3 = MLMultiArray(concatenating: [multiarray1, multiarray2],
                               axis: 0,
                               dataType: .int32)

assert(multiArray3.shape == [3, 5, 7])
```

## See Also

### Creating a multiarray

- [`init(_:)`](init(__)~00a2b9.md) — An MLMultiArray constructed with the FixedWidthInteger elements of the collection converted to Int32.
- [`init(shape:dataType:)`](init(shape_datatype_)~9df7a6.md) — Creates a multidimensional array with a shape and type.
- [`init(shape:dataType:strides:)`](init(shape_datatype_strides_)~91d871.md) — Creates the object with specified strides.
- [`init(dataPointer:shape:dataType:strides:deallocator:)`](init(datapointer_shape_datatype_strides_deallocator_)~7b20f8.md) — Creates a multiarray from a data pointer.
- [`init(pixelBuffer:shape:)`](init(pixelbuffer_shape_)~9c58cb.md) — Creates a multiarray sharing the surface of a pixel buffer.
- [`MLMultiArrayDataType`](../mlmultiarraydatatype.md) — Constants that define the underlying element types a multiarray can store.
