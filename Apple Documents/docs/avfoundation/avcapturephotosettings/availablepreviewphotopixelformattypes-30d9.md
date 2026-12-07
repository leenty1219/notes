---
title: "availablePreviewPhotoPixelFormatTypes"
path: /documentation/avfoundation/avcapturephotosettings/availablepreviewphotopixelformattypes-30d9
url: https://developer.apple.com/documentation/avfoundation/avcapturephotosettings/availablepreviewphotopixelformattypes-30d9
kind: property
module: AVFoundation
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 17.0+"
---

# availablePreviewPhotoPixelFormatTypes

*Instance Property*

An array of available of pixel format types available to specify a preview photo format.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 17.0+

```swift
@nonobjc var availablePreviewPhotoPixelFormatTypes: [OSType] { get }
```

## Discussion

The array is sorted so that preview formats requiring fewer conversions come first.

## See Also

### Enabling preview and thumbnail delivery

- [`previewPhotoFormat`](previewphotoformat.md) — A dictionary describing the format for delivery of preview-sized images alongside the main photo.
- [`embeddedThumbnailPhotoFormat`](embeddedthumbnailphotoformat.md) — A dictionary describing the format for delivery of thumbnail images embedded in photo file output.
- [`availableRawEmbeddedThumbnailPhotoCodecTypes`](availablerawembeddedthumbnailphotocodectypes.md) — An array of video codec types compatible with the photo settings for embedding raw thumbnail images in photo file output.
- [`rawEmbeddedThumbnailPhotoFormat`](rawembeddedthumbnailphotoformat.md) — A dictionary describing the format for delivery of raw thumbnail images embedded in photo file output.
- [`availableEmbeddedThumbnailPhotoCodecTypes`](availableembeddedthumbnailphotocodectypes.md) — An array of video codec types compatible with the photo settings for embedding thumbnail images in photo file output.
