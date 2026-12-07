---
title: "enablePostProcessing"
path: /documentation/avfoundation/avvideocompositioninstruction-swift.class/enablepostprocessing
url: https://developer.apple.com/documentation/avfoundation/avvideocompositioninstruction-swift.class/enablepostprocessing
kind: property
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+"
---

# enablePostProcessing

*Instance Property*

A Boolean value that indicates whether the instruction requires post processing.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+

```swift
var enablePostProcessing: Bool { get }
```

## Discussion

A value of [`false`](../../swift/false.md) indicates that no post processing is required for the whole duration of the video composition instruction. The composition process is more efficient if the value is [`false`](../../swift/false.md).

The value is [`true`](../../swift/true.md) by default.

## See Also

### Inspecting the instruction

- [`backgroundColor`](backgroundcolor.md) — The background color of the composition.
- [`layerInstructions`](layerinstructions.md) — Instructions that specify how to layer and compose video frames from source tracks.
- [`timeRange`](timerange.md) — The time range to which the instruction applies.
