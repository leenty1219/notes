---
title: "bitsPerComponent"
path: /documentation/coregraphics/cgimage/bitspercomponent
url: https://developer.apple.com/documentation/coregraphics/cgimage/bitspercomponent
kind: property
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# bitsPerComponent

*Instance Property*

Returns the number of bits allocated for a single color component of a bitmap image.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
var bitsPerComponent: Int { get }
```

## Description

Possible values are 1, 2, 4, or 8. For example, for a 16-bit RGB(A) colorspace, the function would return a value of 4 bits per color component.

## See Also

### Examining an image

- [`isMask`](ismask.md) — Returns whether a bitmap image is an image mask.
- [`width`](width.md) — Returns the width of a bitmap image, in pixels.
- [`height`](height.md) — Returns the height of a bitmap image.
- [`bitsPerPixel`](bitsperpixel.md) — Returns the number of bits allocated for a single pixel in a bitmap image.
- [`bytesPerRow`](bytesperrow.md) — Returns the number of bytes allocated for a single row of a bitmap image.
- [`colorSpace`](colorspace.md) — Return the color space for a bitmap image.
- [`alphaInfo`](alphainfo.md) — Returns the alpha channel information for a bitmap image.
- [`CGImageAlphaInfo`](../cgimagealphainfo.md) — Storage options for alpha component data.
- [`dataProvider`](dataprovider.md) — Returns the data provider for a bitmap image or image mask.
- [`decode`](decode.md) — Returns the decode array for a bitmap image.
- [`shouldInterpolate`](shouldinterpolate.md) — Returns the interpolation setting for a bitmap image.
- [`renderingIntent`](renderingintent.md) — Returns the rendering intent setting for a bitmap image.
- [`bitmapInfo`](bitmapinfo.md) — Returns the bitmap information for a bitmap image.
- [`CGBitmapInfo`](../cgbitmapinfo.md) — Component information for a bitmap image.
- [`utType`](uttype.md) — The Universal Type Identifier for the image.
