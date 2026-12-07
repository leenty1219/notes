---
title: "compositionTime"
path: /documentation/avfoundation/avasynchronousciimagefilteringrequest/compositiontime
url: https://developer.apple.com/documentation/avfoundation/avasynchronousciimagefilteringrequest/compositiontime
kind: property
module: AVFoundation
platforms: "iOS 9.0+ (deprecated 27.0), iPadOS 9.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.11+ (deprecated 27.0), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0)"
---

# compositionTime

*Instance Property*

The time in the video composition corresponding to the frame being processed.

**Availability:** iOS 9.0+ (deprecated 27.0), iPadOS 9.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.11+ (deprecated 27.0), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0)

```swift
var compositionTime: CMTime { get }
```

## Discussion

You can use this property to vary the parameters of a filter over time.

## See Also

### Getting contextual information for filtering

- [`renderSize`](rendersize.md) — The width and height, in pixels, of the frame being processed. *(deprecated)*
