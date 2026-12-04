---
title: "init(_:)"
path: /documentation/coreml/mlmultiarray/init(_:)
url: https://developer.apple.com/documentation/coreml/mlmultiarray/init(_:)
kind: init
module: Core ML
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# init(_:)

*Initializer*

An MLMultiArray constructed with the FixedWidthInteger elements of the collection converted to Int32.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
convenience init<C>(_ data: C) throws where C : Collection, C.Element : FixedWidthInteger
```

## Discussion

```
let v:[Int32] = [3, 2, 1]
let m = try MLMultiArray(v)
print(m)
Int32 3 vector
[3,2,1]
```

This initializer will trap if called with data containing FixedWidthInteger elements that cannot be safely converted to Int32, but it is safe to use with wider types so long as the actual data is within range.

```
let a = try MLMultiArray([Int.max]) // trap!
let b = try MLMultiArray([Int(Int32.max), Int(Int32.min)]) // This is fine.
```

## See Also

### Creating a multiarray

- [`init(shape:dataType:)`](init(shape_datatype_)~9df7a6.md) — Creates a multidimensional array with a shape and type.
- [`init(shape:dataType:strides:)`](init(shape_datatype_strides_)~91d871.md) — Creates the object with specified strides.
- [`init(dataPointer:shape:dataType:strides:deallocator:)`](init(datapointer_shape_datatype_strides_deallocator_)~7b20f8.md) — Creates a multiarray from a data pointer.
- [`init(byConcatenatingMultiArrays:alongAxis:dataType:)`](init(byconcatenatingmultiarrays_alongaxis_datatype_)~32da3e.md) — Merges an array of multiarrays into one multiarray along an axis.
- [`init(pixelBuffer:shape:)`](init(pixelbuffer_shape_)~9c58cb.md) — Creates a multiarray sharing the surface of a pixel buffer.
- [`MLMultiArrayDataType`](../mlmultiarraydatatype.md) — Constants that define the underlying element types a multiarray can store.
