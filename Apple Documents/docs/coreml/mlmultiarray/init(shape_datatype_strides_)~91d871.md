---
title: "init(shape:dataType:strides:)"
path: /documentation/coreml/mlmultiarray/init(shape:datatype:strides:)
url: https://developer.apple.com/documentation/coreml/mlmultiarray/init(shape:datatype:strides:)
kind: init
module: Core ML
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# init(shape:dataType:strides:)

*Initializer*

Creates the object with specified strides.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
convenience init(shape: [Int], dataType: MLMultiArrayDataType, strides: [Int])
```

## Parameters

- `shape`: The shape
- `dataType`: The data type
- `strides`: The strides.

## Discussion

The contents of the object are left uninitialized; the client must initialize it.

## See Also

### Creating a multiarray

- [`init(_:)`](init(__)~00a2b9.md) — An MLMultiArray constructed with the FixedWidthInteger elements of the collection converted to Int32.
- [`init(shape:dataType:)`](init(shape_datatype_)~9df7a6.md) — Creates a multidimensional array with a shape and type.
- [`init(dataPointer:shape:dataType:strides:deallocator:)`](init(datapointer_shape_datatype_strides_deallocator_)~7b20f8.md) — Creates a multiarray from a data pointer.
- [`init(byConcatenatingMultiArrays:alongAxis:dataType:)`](init(byconcatenatingmultiarrays_alongaxis_datatype_)~32da3e.md) — Merges an array of multiarrays into one multiarray along an axis.
- [`init(pixelBuffer:shape:)`](init(pixelbuffer_shape_)~9c58cb.md) — Creates a multiarray sharing the surface of a pixel buffer.
- [`MLMultiArrayDataType`](../mlmultiarraydatatype.md) — Constants that define the underlying element types a multiarray can store.
