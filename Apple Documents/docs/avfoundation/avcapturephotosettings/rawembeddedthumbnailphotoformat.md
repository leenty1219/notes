---
title: "rawEmbeddedThumbnailPhotoFormat"
path: /documentation/avfoundation/avcapturephotosettings/rawembeddedthumbnailphotoformat
url: https://developer.apple.com/documentation/avfoundation/avcapturephotosettings/rawembeddedthumbnailphotoformat
kind: property
module: AVFoundation
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 14.0+, tvOS 17.0+"
---

# rawEmbeddedThumbnailPhotoFormat

*Instance Property*

A dictionary describing the format for delivery of raw thumbnail images embedded in photo file output.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 14.0+, tvOS 17.0+

```swift
var rawEmbeddedThumbnailPhotoFormat: [String : Any]? { get set }
```

## Mentioned in

- [Capturing photos in RAW and Apple ProRAW formats](../capturing-photos-in-raw-and-apple-proraw-formats.md)

## See Also

### Enabling preview and thumbnail delivery

- [`previewPhotoFormat`](previewphotoformat.md) — A dictionary describing the format for delivery of preview-sized images alongside the main photo.
- [`availablePreviewPhotoPixelFormatTypes`](availablepreviewphotopixelformattypes-30d9.md) — An array of available of pixel format types available to specify a preview photo format.
- [`embeddedThumbnailPhotoFormat`](embeddedthumbnailphotoformat.md) — A dictionary describing the format for delivery of thumbnail images embedded in photo file output.
- [`availableRawEmbeddedThumbnailPhotoCodecTypes`](availablerawembeddedthumbnailphotocodectypes.md) — An array of video codec types compatible with the photo settings for embedding raw thumbnail images in photo file output.
- [`availableEmbeddedThumbnailPhotoCodecTypes`](availableembeddedthumbnailphotocodectypes.md) — An array of video codec types compatible with the photo settings for embedding thumbnail images in photo file output.
