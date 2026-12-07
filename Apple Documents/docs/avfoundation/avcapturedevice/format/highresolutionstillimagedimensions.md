---
title: "highResolutionStillImageDimensions"
path: /documentation/avfoundation/avcapturedevice/format/highresolutionstillimagedimensions
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/format/highresolutionstillimagedimensions
kind: property
module: AVFoundation
platforms: "iOS 8.0+ (deprecated 16.0), iPadOS 8.0+ (deprecated 16.0), Mac Catalyst 14.0+ (deprecated 16.0)"
---

# highResolutionStillImageDimensions

*Instance Property*

The highest resolution still image the system can produce for this format.

**Availability:** iOS 8.0+ (deprecated 16.0), iPadOS 8.0+ (deprecated 16.0), Mac Catalyst 14.0+ (deprecated 16.0)

```swift
var highResolutionStillImageDimensions: CMVideoDimensions { get }
```

## Discussion

Normally, the [`AVCaptureStillImageOutput`](../../avcapturestillimageoutput.md) class emits images with the same dimensions as the source [`AVCaptureDevice`](../../avcapturedevice.md) instance’s [`activeFormat`](../activeformat.md). However, if you set `highResolutionStillImageOutputEnabled` to [`true`](../../../swift/true.md), [`AVCaptureStillImageOutput`](../../avcapturestillimageoutput.md) emits still images with its source [`AVCaptureDevice`](../../avcapturedevice.md) instance’s `activeFormat.highResolutionStillImageDimensions` dimensions.
