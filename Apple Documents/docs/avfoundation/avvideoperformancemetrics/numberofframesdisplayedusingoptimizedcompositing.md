---
title: "numberOfFramesDisplayedUsingOptimizedCompositing"
path: /documentation/avfoundation/avvideoperformancemetrics/numberofframesdisplayedusingoptimizedcompositing
url: https://developer.apple.com/documentation/avfoundation/avvideoperformancemetrics/numberofframesdisplayedusingoptimizedcompositing
kind: property
module: AVFoundation
platforms: "iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+, macOS 14.4+, tvOS 17.4+, visionOS 1.1+"
---

# numberOfFramesDisplayedUsingOptimizedCompositing

*Instance Property*

The total number of full screen frames rendered in a special power-efficient mode that didn’t require compositing with other UI elements.

**Availability:** iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+, macOS 14.4+, tvOS 17.4+, visionOS 1.1+

```swift
var numberOfFramesDisplayedUsingOptimizedCompositing: Int { get }
```

## See Also

### Inspecting metrics

- [`numberOfCorruptedFrames`](numberofcorruptedframes.md) — The total number of corrupted frames.
- [`numberOfDroppedFrames`](numberofdroppedframes.md) — The total number of frames the system drops prior to decoding or from missing the display deadline.
- [`totalAccumulatedFrameDelay`](totalaccumulatedframedelay.md) — The accumulated amount of time between the prescribed presentation times of displayed video frames and their actual time of display.
- [`totalNumberOfFrames`](totalnumberofframes.md) — The total number of frames that display if no frames drop.
