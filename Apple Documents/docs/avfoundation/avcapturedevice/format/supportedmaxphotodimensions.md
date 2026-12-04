---
title: "supportedMaxPhotoDimensions"
path: /documentation/avfoundation/avcapturedevice/format/supportedmaxphotodimensions
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/format/supportedmaxphotodimensions
kind: property
module: AVFoundation
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 17.0+"
---

# supportedMaxPhotoDimensions

*Instance Property*

The maximum photo dimension this format supports.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 17.0+

```swift
@nonobjc var supportedMaxPhotoDimensions: [CMVideoDimensions] { get }
```

## See Also

### Determining photo quality

- [`isHighPhotoQualitySupported`](ishighphotoqualitysupported.md) — A Boolean value that indicates whether this format supports high-quality capture with the current quality prioritization setting.
- [`isHighestPhotoQualitySupported`](ishighestphotoqualitysupported.md) — A Boolean value that indicates whether this format supports the highest photo quality that the platform delivers.
