---
title: "customVideoCompositor"
path: /documentation/avfoundation/avassetimagegenerator/customvideocompositor
url: https://developer.apple.com/documentation/avfoundation/avassetimagegenerator/customvideocompositor
kind: property
module: AVFoundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+"
---

# customVideoCompositor

*Instance Property*

A custom video compositor to use when extracting images from assets with multiple video tracks.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+

```swift
var customVideoCompositor: (any AVVideoCompositing)? { get }
```

## See Also

### Configuring compositing

- [`videoComposition`](videocomposition.md) — A video composition to use when extracting images from assets with multiple video tracks.
