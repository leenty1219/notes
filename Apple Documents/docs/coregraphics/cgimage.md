---
title: "CGImage"
path: /documentation/coregraphics/cgimage
url: https://developer.apple.com/documentation/coregraphics/cgimage
kind: class
module: Core Graphics
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CGImage

*Class*

A bitmap image or image mask.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
class CGImage
```

## Overview

A bitmap image is a rectangular array of pixels, each of which represents a single sample or data point from a source image.

## Topics

### Creating images

- [`init(width:height:bitsPerComponent:bitsPerPixel:bytesPerRow:space:bitmapInfo:provider:decode:shouldInterpolate:intent:)`](cgimage/init(width_height_bitspercomponent_bitsperpixel_bytesperrow_space_bitmapinfo_provider_decode_shouldinterpolate_intent_)~9d2577.md) — Creates a bitmap image from data supplied by a data provider.
- [`init(jpegDataProviderSource:decode:shouldInterpolate:intent:)`](cgimage/init(jpegdataprovidersource_decode_shouldinterpolate_intent_)~4a60b4.md) — Creates a bitmap image using JPEG-encoded data supplied by a data provider.
- [`init(pngDataProviderSource:decode:shouldInterpolate:intent:)`](cgimage/init(pngdataprovidersource_decode_shouldinterpolate_intent_)~5fd717.md) — Creates a bitmap image using PNG-encoded data supplied by a data provider.
- [`init(headroom:width:height:bitsPerComponent:bitsPerPixel:bytesPerRow:space:bitmapInfo:provider:decode:shouldInterpolate:intent:)`](cgimage/init(headroom_width_height_bitspercomponent_bitsperpixel_bytesperrow_space_bitmapinfo_provider_decode_shouldinterpolate_~e54306.md)

### Examining an image

- [`isMask`](cgimage/ismask.md) — Returns whether a bitmap image is an image mask.
- [`width`](cgimage/width.md) — Returns the width of a bitmap image, in pixels.
- [`height`](cgimage/height.md) — Returns the height of a bitmap image.
- [`bitsPerComponent`](cgimage/bitspercomponent.md) — Returns the number of bits allocated for a single color component of a bitmap image.
- [`bitsPerPixel`](cgimage/bitsperpixel.md) — Returns the number of bits allocated for a single pixel in a bitmap image.
- [`bytesPerRow`](cgimage/bytesperrow.md) — Returns the number of bytes allocated for a single row of a bitmap image.
- [`colorSpace`](cgimage/colorspace.md) — Return the color space for a bitmap image.
- [`alphaInfo`](cgimage/alphainfo.md) — Returns the alpha channel information for a bitmap image.
- [`CGImageAlphaInfo`](cgimagealphainfo.md) — Storage options for alpha component data.
- [`dataProvider`](cgimage/dataprovider.md) — Returns the data provider for a bitmap image or image mask.
- [`decode`](cgimage/decode.md) — Returns the decode array for a bitmap image.
- [`shouldInterpolate`](cgimage/shouldinterpolate.md) — Returns the interpolation setting for a bitmap image.
- [`renderingIntent`](cgimage/renderingintent.md) — Returns the rendering intent setting for a bitmap image.
- [`bitmapInfo`](cgimage/bitmapinfo.md) — Returns the bitmap information for a bitmap image.
- [`CGBitmapInfo`](cgbitmapinfo.md) — Component information for a bitmap image.
- [`utType`](cgimage/uttype.md) — The Universal Type Identifier for the image.

### Copying an image

- [`copy()`](cgimage/copy().md) — Creates a copy of a bitmap image.
- [`copy(colorSpace:)`](cgimage/copy(colorspace_)~e6243a.md) — Creates a copy of a bitmap image, replacing its colorspace.

### Creating images by modifying an image

- [`cropping(to:)`](cgimage/cropping(to_)~6d9d22.md) — Creates a bitmap image using the data contained within a subregion of an existing bitmap image.
- [`masking(_:)`](cgimage/masking(__)~46e54c.md) — Creates a bitmap image from an existing image and an image mask.
- [`copy(maskingColorComponents:)`](cgimage/copy(maskingcolorcomponents_)~72bdbf.md)

### Creating image masks

- [`init(maskWidth:height:bitsPerComponent:bitsPerPixel:bytesPerRow:provider:decode:shouldInterpolate:)`](cgimage/init(maskwidth_height_bitspercomponent_bitsperpixel_bytesperrow_provider_decode_shouldinterpolate_)~fcbe22.md) — Creates a bitmap image mask from data supplied by a data provider.

### Adopting high dynamic range (HDR)

- [Enhancing high dynamic range image rendering](adopting-advancements-in-hdr-image-rendering.md) — Improve your app’s High Dynamic Range (HDR) image support with metadata.
- [`contentHeadroom`](cgimage/contentheadroom.md)
- [`calculatedContentHeadroom`](cgimage/calculatedcontentheadroom.md)
- [`contentAverageLightLevel`](cgimage/contentaveragelightlevel.md)
- [`calculatedContentAverageLightLevel`](cgimage/calculatedcontentaveragelightlevel.md)
- [`copy(contentAverageLightLevel:)`](cgimage/copy(contentaveragelightlevel_)~02cbee.md)
- [`copyWithCalculatedHDRStats()`](cgimage/copywithcalculatedhdrstats().md)

### Constants

- [`CGImageAlphaInfo`](cgimagealphainfo.md) — Storage options for alpha component data.
- [`CGBitmapInfo`](cgbitmapinfo.md) — Component information for a bitmap image.
- [Host Endian Bitmap Formats](host-endian-bitmap-formats.md) — Bit-depth constants for image bitmaps in host-endian byte order.

### Working with Core Foundation types

- [`typeID`](cgimage/typeid.md) — Returns the type identifier for CGImage objects.

### Instance properties

- [`byteOrderInfo`](cgimage/byteorderinfo.md)
- [`containsImageSpecificToneMappingMetadata`](cgimage/containsimagespecifictonemappingmetadata.md)
- [`contentHeadroom`](cgimage/contentheadroom.md)
- [`pixelFormatInfo`](cgimage/pixelformatinfo.md)
- [`shouldToneMap`](cgimage/shouldtonemap.md)

## Relationships

### Conforms To

- [`AttachableAsImage`](../testing/attachableasimage.md) — A protocol describing images that can be converted to instances of [Attachment](https://developer.apple.com/documentation/testing/attachment).
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Related Documentation

- [Quartz 2D Programming Guide](https://developer.apple.com/library/archive/documentation/GraphicsImaging/Conceptual/drawingwithquartz2d/Introduction/Introduction.html#//apple_ref/doc/uid/TP30001066)

### 2D Drawing

- [`CGContext`](cgcontext.md) — A Quartz 2D drawing environment.
- [`CGPath`](cgpath.md) — An immutable graphics path: a mathematical description of shapes or lines to be drawn in a graphics context.
- [`CGMutablePath`](cgmutablepath.md) — A mutable graphics path: a mathematical description of shapes or lines to be drawn in a graphics context.
- [`CGLayer`](cglayer.md) — An offscreen context for reusing content drawn with Core Graphics.
