---
title: "videoComposition"
path: /documentation/avfoundation/avassetexportsession/videocomposition
url: https://developer.apple.com/documentation/avfoundation/avassetexportsession/videocomposition
kind: property
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+"
---

# videoComposition

*Instance Property*

An optional object that provides instructions for how to composite frames of video.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+

```swift
@NSCopying var videoComposition: AVVideoComposition? { get set }
```

## Discussion

The default value is `nil`.

This property is key-value observable.

## See Also

### Configuring video output

- [`customVideoCompositor`](customvideocompositor.md) — An optional custom object to use when compositing video frames.
