---
title: "CGColorConversionInfo"
path: /documentation/coregraphics/cgcolorconversioninfo
url: https://developer.apple.com/documentation/coregraphics/cgcolorconversioninfo
kind: class
module: Core Graphics
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CGColorConversionInfo

*Class*

An object that describes how to convert between color spaces for use by other system services.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
class CGColorConversionInfo
```

## Overview

A [`CGColorConversionInfo`](cgcolorconversioninfo.md) object specifies a conversion between two or more color spaces, including information about the intent of the conversion. You use color conversion objects to specify the work to be done by an [`MPSImageConversion`](../metalperformanceshaders/mpsimageconversion.md) filter, which can then perform GPU-accelerated image conversion.

## Topics

### Creating a Color Conversion

- [`init(src:dst:)`](cgcolorconversioninfo/init(src_dst_)~7c52fd.md) — Creates a conversion between two specified color spaces.
- [`init(optionsSrc:dst:options:)`](cgcolorconversioninfo/init(optionssrc_dst_options_)~7fc5cf.md)
- [`CGColorConversionInfoTransformType`](cgcolorconversioninfotransformtype.md) — Constants describing how a color conversion uses color spaces.

### Working with Core Foundation Types

- [`typeID`](cgcolorconversioninfo/typeid.md) — Returns the Core Foundation type identifier for a color conversion info data type.

### Instance Methods

- [`convert(width:height:to:format:from:format:options:)`](cgcolorconversioninfo/convert(width_height_to_format_from_format_options_)~748c17.md)

### Initializers

- [`init(src:srcHeadroom:dst:dstHeadroom:toneMapping:options:_:)`](cgcolorconversioninfo/init(src_srcheadroom_dst_dstheadroom_tonemapping_options___)~b49537.md) *(deprecated)*

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.

## See Also

### Colors and Fonts

- [`CGColor`](cgcolor.md) — A set of components that define a color, with a color space specifying how to interpret them.
- [`CGColorSpace`](cgcolorspace.md) — A profile that specifies how to interpret a color value for display.
- [`CGFont`](cgfont.md) — A set of character glyphs and layout information for drawing text.
