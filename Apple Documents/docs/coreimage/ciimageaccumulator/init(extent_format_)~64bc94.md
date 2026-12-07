---
title: "init(extent:format:)"
path: /documentation/coreimage/ciimageaccumulator/init(extent:format:)
url: https://developer.apple.com/documentation/coreimage/ciimageaccumulator/init(extent:format:)
kind: init
module: Core Image
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+"
---

# init(extent:format:)

*Initializer*

Initializes an image accumulator with the specified extent and pixel format.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+

```swift
init?(extent: CGRect, format: CIFormat)
```

## Parameters

- `extent`: A rectangle that specifies the x-value of the rectangle origin, the y-value of the rectangle origin, and the width and height.
- `format`: The format and size of each pixel. You must supply a pixel format constant, such askCIFormatARGB8  (32 bit-per-pixel, fixed-point pixel format) or kCIFormatRGBAf (128 bit-per-pixel, floating-point pixel format). See [`CIImage`](../ciimage.md) for more information about pixel format constants.

## Return Value

The initialized image accumulator object.

## See Also

### Initializing an Image Accumulator

- [`init(extent:format:colorSpace:)`](init(extent_format_colorspace_)~936ce5.md) — Initializes an image accumulator with the specified extent, pixel format, and color space.
