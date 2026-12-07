---
title: "enablePostProcessing"
path: /documentation/avfoundation/avmutablevideocompositioninstruction/enablepostprocessing
url: https://developer.apple.com/documentation/avfoundation/avmutablevideocompositioninstruction/enablepostprocessing
kind: property
module: AVFoundation
platforms: "iOS 4.0+ (deprecated 26.0), iPadOS 4.0+ (deprecated 26.0), Mac Catalyst 13.1+ (deprecated 26.0), macOS 10.7+ (deprecated 26.0), tvOS 9.0+ (deprecated 26.0), visionOS 1.0+ (deprecated 26.0)"
---

# enablePostProcessing

*Instance Property*

A Boolean value that indicates whether the instruction requires post processing.

**Availability:** iOS 4.0+ (deprecated 26.0), iPadOS 4.0+ (deprecated 26.0), Mac Catalyst 13.1+ (deprecated 26.0), macOS 10.7+ (deprecated 26.0), tvOS 9.0+ (deprecated 26.0), visionOS 1.0+ (deprecated 26.0)

```swift
var enablePostProcessing: Bool { get set }
```

## Discussion

If no post processing is required for the whole duration of the video composition instruction, set this property to [`false`](../../swift/false.md) to make the composition process more efficient.

The value is [`true`](../../swift/true.md) by default.

## See Also

### Configuring the instructions

- [`backgroundColor`](backgroundcolor.md) — The background color of the composition. *(deprecated)*
- [`layerInstructions`](layerinstructions.md) — Instructions that specify how to layer and compose video frames from source tracks. *(deprecated)*
- [`timeRange`](timerange.md) — The time range to which the instruction applies. *(deprecated)*
