---
title: "renderSize"
path: /documentation/avfoundation/avasynchronousciimagefilteringrequest/rendersize
url: https://developer.apple.com/documentation/avfoundation/avasynchronousciimagefilteringrequest/rendersize
kind: property
module: AVFoundation
platforms: "iOS 9.0+ (deprecated 27.0), iPadOS 9.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.11+ (deprecated 27.0), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0)"
---

# renderSize

*Instance Property*

The width and height, in pixels, of the frame being processed.

**Availability:** iOS 9.0+ (deprecated 27.0), iPadOS 9.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.11+ (deprecated 27.0), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0)

```swift
var renderSize: CGSize { get }
```

## Discussion

You can use this property if you need to work with Core Image filters that apply transforms to the image.

## See Also

### Getting contextual information for filtering

- [`compositionTime`](compositiontime.md) — The time in the video composition corresponding to the frame being processed. *(deprecated)*
