---
title: "videoRange"
path: /documentation/avfoundation/avassetvariant/videoattributes-swift.class/videorange
url: https://developer.apple.com/documentation/avfoundation/avassetvariant/videoattributes-swift.class/videorange
kind: property
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# videoRange

*Instance Property*

The video range of the variant.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
var videoRange: AVVideoRange { get }
```

## Discussion

The property defaults to [`sdr`](../../avvideorange/sdr.md).

## See Also

### Inspecting the attributes

- [`codecTypes`](codectypes.md) — The video sample codec types present in the variant’s renditions.
- [`nominalFrameRate`](nominalframerate.md) — The nominal frame rate of the variant’s renditions.
- [`presentationSize`](presentationsize.md) — The presentation size of the variant’s renditions.
- [`AVVideoRange`](../../avvideorange.md) — Constants that describe a video variant’s dynamic range.
- [`videoLayoutAttributes`](videolayoutattributes.md) — Attributes that describe the layout of the video content.
- [`AVAssetVariant.VideoAttributes.LayoutAttributes`](layoutattributes.md) — Attributes that describe the layout of video content.
