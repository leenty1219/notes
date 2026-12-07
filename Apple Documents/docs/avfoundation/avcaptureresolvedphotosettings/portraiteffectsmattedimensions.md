---
title: "portraitEffectsMatteDimensions"
path: /documentation/avfoundation/avcaptureresolvedphotosettings/portraiteffectsmattedimensions
url: https://developer.apple.com/documentation/avfoundation/avcaptureresolvedphotosettings/portraiteffectsmattedimensions
kind: property
module: AVFoundation
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 14.0+, tvOS 17.0+"
---

# portraitEffectsMatteDimensions

*Instance Property*

The size, in pixels, of the portrait effects matte that the capture delivers.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 14.0+, tvOS 17.0+

```swift
var portraitEffectsMatteDimensions: CMVideoDimensions { get }
```

## Mentioned in

- [Configuring camera capture to collect a Portrait Effects matte](../configuring-camera-capture-to-collect-a-portrait-effects-matte.md)

## See Also

### Examining output dimensions

- [`photoDimensions`](photodimensions.md) — The size, in pixels, of the photo image (in a processed format, such as JPEG) that the capture delivers.
- [`deferredPhotoProxyDimensions`](deferredphotoproxydimensions.md) — The resolved dimensions of the photo proxy when using deferred photo delivery.
- [`rawPhotoDimensions`](rawphotodimensions.md) — The size, in pixels, of the RAW-format photo image that the capture delivers.
- [`previewDimensions`](previewdimensions.md) — The size, in pixels, of the preview image that the system delivers with the capture.
- [`embeddedThumbnailDimensions`](embeddedthumbnaildimensions.md) — The size, in pixels, of the thumbnail image that the capture delivers.
- [`rawEmbeddedThumbnailDimensions`](rawembeddedthumbnaildimensions.md) — The size, in pixels, of the RAW-format embedded thumbnail image that the capture delivers.
- [`livePhotoMovieDimensions`](livephotomoviedimensions.md) — The size, in pixels, of the Live Photo movie content that the capture delivers.
- [`dimensionsForSemanticSegmentationMatte(ofType:)`](dimensionsforsemanticsegmentationmatte(oftype_)~3335e7.md) — Retrieves the resolved dimensions of the semantic segmentation mattes that the photo output delivers.
- [`photoProcessingTimeRange`](photoprocessingtimerange.md) — The time range in which to expect the system to deliver the photo to the delegate.
