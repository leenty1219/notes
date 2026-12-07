---
title: "isHighestPhotoQualitySupported"
path: /documentation/avfoundation/avcapturedevice/format/ishighestphotoqualitysupported
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/format/ishighestphotoqualitysupported
kind: property
module: AVFoundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 14.0+, tvOS 17.0+"
---

# isHighestPhotoQualitySupported

*Instance Property*

A Boolean value that indicates whether this format supports the highest photo quality that the platform delivers.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 14.0+, tvOS 17.0+

```swift
var isHighestPhotoQualitySupported: Bool { get }
```

## Discussion

The simplest way to capture the highest quality photos is to set [`photo`](../../avcapturesession/preset/photo.md) as your session’s preset. If you’re instead manually setting the capture device’s [`activeFormat`](../activeformat.md) value, select the format whose [`isHighestPhotoQualitySupported`](ishighestphotoqualitysupported.md) property is [`true`](../../../swift/true.md).

## See Also

### Determining photo quality

- [`supportedMaxPhotoDimensions`](supportedmaxphotodimensions.md) — The maximum photo dimension this format supports.
- [`isHighPhotoQualitySupported`](ishighphotoqualitysupported.md) — A Boolean value that indicates whether this format supports high-quality capture with the current quality prioritization setting.
