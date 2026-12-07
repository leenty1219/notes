---
title: "init(pixelBuffer:shape:)"
path: /documentation/coreml/mlmultiarray/init(pixelbuffer:shape:)
url: https://developer.apple.com/documentation/coreml/mlmultiarray/init(pixelbuffer:shape:)
kind: init
module: Core ML
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 12.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# init(pixelBuffer:shape:)

*Initializer*

Creates a multiarray sharing the surface of a pixel buffer.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 12.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
init(pixelBuffer: CVPixelBuffer, shape: [NSNumber])
```

## Parameters

- `pixelBuffer`: The pixel buffer owned by the instance.
- `shape`: The shape of the `MLMultiArray`. The last dimension of `shape` must match the pixel buffer’s width. The product of the rest of the dimensions must match the height.

## Discussion

Use this initializer to create an [`IOSurface`](../../iosurface.md)-backed `MLMultiArray` that reduces the inference latency by avoiding the buffer copy to and from some compute units.

The instance will own the pixel buffer and release it on the deallocation.

The pixel buffer’s pixel format type must be [`kCVPixelFormatType_OneComponent16Half`](../../corevideo/kcvpixelformattype_onecomponent16half.md). The `MLMultiArray` data type is [`MLMultiArrayDataType.float16`](../mlmultiarraydatatype/float16.md).

## See Also

### Creating a multiarray

- [`init(_:)`](init(__)~00a2b9.md) — An MLMultiArray constructed with the FixedWidthInteger elements of the collection converted to Int32.
- [`init(shape:dataType:)`](init(shape_datatype_)~9df7a6.md) — Creates a multidimensional array with a shape and type.
- [`init(shape:dataType:strides:)`](init(shape_datatype_strides_)~91d871.md) — Creates the object with specified strides.
- [`init(dataPointer:shape:dataType:strides:deallocator:)`](init(datapointer_shape_datatype_strides_deallocator_)~7b20f8.md) — Creates a multiarray from a data pointer.
- [`init(byConcatenatingMultiArrays:alongAxis:dataType:)`](init(byconcatenatingmultiarrays_alongaxis_datatype_)~32da3e.md) — Merges an array of multiarrays into one multiarray along an axis.
- [`MLMultiArrayDataType`](../mlmultiarraydatatype.md) — Constants that define the underlying element types a multiarray can store.
