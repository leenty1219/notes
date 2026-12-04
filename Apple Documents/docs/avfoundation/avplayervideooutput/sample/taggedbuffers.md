---
title: "taggedBuffers"
path: /documentation/avfoundation/avplayervideooutput/sample/taggedbuffers
url: https://developer.apple.com/documentation/avfoundation/avplayervideooutput/sample/taggedbuffers
kind: property
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# taggedBuffers

*Instance Property*

An array of CMTaggedBuffers containing the frame for the specified time.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
let taggedBuffers: [CMTaggedDynamicBuffer]
```

## See Also

### Inspecting a sample

- [`activeConfiguration`](activeconfiguration.md) — The active configuration that this sample was derived from.
- [`presentationTime`](presentationtime.md) — A CMTime representing the true display deadline for this sample in terms of the corresponding AVPlayerItem’s timebase.
