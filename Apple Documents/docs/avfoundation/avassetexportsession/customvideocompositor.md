---
title: "customVideoCompositor"
path: /documentation/avfoundation/avassetexportsession/customvideocompositor
url: https://developer.apple.com/documentation/avfoundation/avassetexportsession/customvideocompositor
kind: property
module: AVFoundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+"
---

# customVideoCompositor

*Instance Property*

An optional custom object to use when compositing video frames.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+

```swift
var customVideoCompositor: (any AVVideoCompositing)? { get }
```

## See Also

### Configuring video output

- [`videoComposition`](videocomposition.md) — An optional object that provides instructions for how to composite frames of video.
