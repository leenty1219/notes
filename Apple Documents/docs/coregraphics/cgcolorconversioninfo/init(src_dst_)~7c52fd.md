---
title: "init(src:dst:)"
path: /documentation/coregraphics/cgcolorconversioninfo/init(src:dst:)
url: https://developer.apple.com/documentation/coregraphics/cgcolorconversioninfo/init(src:dst:)
kind: init
module: Core Graphics
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# init(src:dst:)

*Initializer*

Creates a conversion between two specified color spaces.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
init?(src: CGColorSpace, dst: CGColorSpace)
```

## Parameters

- `src`: The source color space from which color values are to be converted.
- `dst`: The destination color space to which colors are to be converted.

## Return Value

A color conversion object, or `nil` if no conversion between the specified color spaces is allowed.

## Discussion

The source and destination color spaces must be calibrated color spaces (that is, not device-specific or indexed color spaces).

You can use a color conversion object to create [`MPSImageConversion`](../../metalperformanceshaders/mpsimageconversion.md) filters that perform GPU-accelerated color space conversion.

## See Also

### Creating a Color Conversion

- [`init(optionsSrc:dst:options:)`](init(optionssrc_dst_options_)~7fc5cf.md)
- [`CGColorConversionInfoTransformType`](../cgcolorconversioninfotransformtype.md) — Constants describing how a color conversion uses color spaces.
