---
title: "init(jpegDataProviderSource:decode:shouldInterpolate:intent:)"
path: /documentation/coregraphics/cgimage/init(jpegdataprovidersource:decode:shouldinterpolate:intent:)
url: https://developer.apple.com/documentation/coregraphics/cgimage/init(jpegdataprovidersource:decode:shouldinterpolate:intent:)
kind: init
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.1+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# init(jpegDataProviderSource:decode:shouldInterpolate:intent:)

*Initializer*

Creates a bitmap image using JPEG-encoded data supplied by a data provider.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.1+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
init?(jpegDataProviderSource source: CGDataProvider, decode: UnsafePointer<CGFloat>?, shouldInterpolate: Bool, intent: CGColorRenderingIntent)
```

## Parameters

- `source`: A data provider supplying JPEG-encoded data.
- `decode`: The decode array for the image. Typically a decode array is unnecessary, and you should pass `NULL`.
- `shouldInterpolate`: A Boolean value that specifies whether interpolation should occur. The interpolation setting specifies whether a pixel-smoothing algorithm should be applied to the image.
- `intent`: A CGColorRenderingIntent constant that specifies how to handle colors that are not located within the gamut of the destination color space of a graphics context.

## Return Value

A new CGImage. In Objective-C, you’re responsible for releasing this object by calling [`CGImageRelease`](../cgimagerelease.md).

## See Also

### Creating images

- [`init(width:height:bitsPerComponent:bitsPerPixel:bytesPerRow:space:bitmapInfo:provider:decode:shouldInterpolate:intent:)`](init(width_height_bitspercomponent_bitsperpixel_bytesperrow_space_bitmapinfo_provider_decode_shouldinterpolate_intent_)~9d2577.md) — Creates a bitmap image from data supplied by a data provider.
- [`init(pngDataProviderSource:decode:shouldInterpolate:intent:)`](init(pngdataprovidersource_decode_shouldinterpolate_intent_)~5fd717.md) — Creates a bitmap image using PNG-encoded data supplied by a data provider.
- [`init(headroom:width:height:bitsPerComponent:bitsPerPixel:bytesPerRow:space:bitmapInfo:provider:decode:shouldInterpolate:intent:)`](init(headroom_width_height_bitspercomponent_bitsperpixel_bytesperrow_space_bitmapinfo_provider_decode_shouldinterpolate_~e54306.md)
