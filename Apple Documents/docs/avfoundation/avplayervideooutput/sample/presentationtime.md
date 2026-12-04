---
title: "presentationTime"
path: /documentation/avfoundation/avplayervideooutput/sample/presentationtime
url: https://developer.apple.com/documentation/avfoundation/avplayervideooutput/sample/presentationtime
kind: property
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# presentationTime

*Instance Property*

A CMTime representing the true display deadline for this sample in terms of the corresponding AVPlayerItem’s timebase.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
let presentationTime: CMTime
```

## See Also

### Inspecting a sample

- [`activeConfiguration`](activeconfiguration.md) — The active configuration that this sample was derived from.
- [`taggedBuffers`](taggedbuffers.md) — An array of CMTaggedBuffers containing the frame for the specified time.
