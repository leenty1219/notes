---
title: "supportedMaxPhotoDimensions"
path: /documentation/avfoundation/avcapturedeviceformat/supportedmaxphotodimensions
url: https://developer.apple.com/documentation/avfoundation/avcapturedeviceformat/supportedmaxphotodimensions
kind: property
module: AVFoundation
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 17.0+"
---

# supportedMaxPhotoDimensions

*Instance Property*

The maximum photo dimension this format supports.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 17.0+

```occ
@property (nonatomic, readonly) NSArray<NSValue *> * supportedMaxPhotoDimensions;
```

## Discussion

The array contains [`NSValue`](../../foundation/nsvalue.md) objects that hold a [`CMVideoDimensions`](../../coremedia/cmvideodimensions.md) structure.

## See Also

### Determining photo quality

- [`isHighPhotoQualitySupported`](../avcapturedevice/format/ishighphotoqualitysupported.md) — A Boolean value that indicates whether this format supports high-quality capture with the current quality prioritization setting.
- [`isHighestPhotoQualitySupported`](../avcapturedevice/format/ishighestphotoqualitysupported.md) — A Boolean value that indicates whether this format supports the highest photo quality that the platform delivers.
