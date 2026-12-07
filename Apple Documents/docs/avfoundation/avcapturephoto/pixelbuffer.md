---
title: "pixelBuffer"
path: /documentation/avfoundation/avcapturephoto/pixelbuffer
url: https://developer.apple.com/documentation/avfoundation/avcapturephoto/pixelbuffer
kind: property
module: AVFoundation
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 14.0+, macOS 10.15+, tvOS 17.0+"
---

# pixelBuffer

*Instance Property*

The uncompressed or RAW image sample buffer for the photo, if requested.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 14.0+, macOS 10.15+, tvOS 17.0+

```swift
var pixelBuffer: CVPixelBuffer? { get }
```

## Mentioned in

- [Capturing uncompressed image data](../capturing-uncompressed-image-data.md)

## Discussion

If you requested photo capture in a RAW format, or in a processed format without compression such as TIFF, you can use this property to access the underlying sample buffer.

If you requested capture in a compressed format such as JPEG or HEVC/HEIF, this property’s value is `nil`. Use the [`fileDataRepresentation()`](filedatarepresentation().md) or [`cgImageRepresentation()`](cgimagerepresentation().md) method to obtain compressed image data.

## See Also

### Accessing photo pixel data

- [`isRawPhoto`](israwphoto.md) — A Boolean value indicating whether this photo object contains RAW format data.
