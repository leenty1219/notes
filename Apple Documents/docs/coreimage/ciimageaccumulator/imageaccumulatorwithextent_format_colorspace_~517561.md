---
title: "imageAccumulatorWithExtent:format:colorSpace:"
path: /documentation/coreimage/ciimageaccumulator/imageaccumulatorwithextent:format:colorspace:
url: https://developer.apple.com/documentation/coreimage/ciimageaccumulator/imageaccumulatorwithextent:format:colorspace:
kind: method
module: Core Image
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+"
---

# imageAccumulatorWithExtent:format:colorSpace:

*Type Method*

Creates an image accumulator with the specified extent, pixel format, and color space.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+

```occ
+ (instancetype) imageAccumulatorWithExtent:(CGRect) extent format:(CIFormat) format colorSpace:(CGColorSpaceRef) colorSpace;
```

## Parameters

- `extent`: A rectangle that specifies the x-value of the rectangle origin, the y-value of the rectangle origin, and the width and height.
- `format`: The format and size of each pixel. You must supply a pixel format constant, such as  kCIFormatARGB8  (32 bit-per-pixel, fixed-point pixel format) or kCIFormatRGBAf (128 bit-per-pixel, floating-point pixel format). See [`CIImage`](../ciimage.md) for more information about pixel format constants.
- `colorSpace`: A [`CGColorSpace`](../../coregraphics/cgcolorspace.md) object describing the color space for the image accumulator.

## Return Value

The image accumulator object.

## See Also

### Related Documentation

- [`init(extent:format:)`](init(extent_format_)~64bc94.md) — Initializes an image accumulator with the specified extent and pixel format.

### Creating an Image Accumulator

- [`imageAccumulatorWithExtent:format:`](imageaccumulatorwithextent_format_~ad8e33.md) — Creates an image accumulator with the specified extent and pixel format.
