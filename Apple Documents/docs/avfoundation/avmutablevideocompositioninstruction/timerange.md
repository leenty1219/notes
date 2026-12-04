---
title: "timeRange"
path: /documentation/avfoundation/avmutablevideocompositioninstruction/timerange
url: https://developer.apple.com/documentation/avfoundation/avmutablevideocompositioninstruction/timerange
kind: property
module: AVFoundation
platforms: "iOS 4.0+ (deprecated 26.0), iPadOS 4.0+ (deprecated 26.0), Mac Catalyst 13.1+ (deprecated 26.0), macOS 10.7+ (deprecated 26.0), tvOS 9.0+ (deprecated 26.0), visionOS 1.0+ (deprecated 26.0)"
---

# timeRange

*Instance Property*

The time range to which the instruction applies.

**Availability:** iOS 4.0+ (deprecated 26.0), iPadOS 4.0+ (deprecated 26.0), Mac Catalyst 13.1+ (deprecated 26.0), macOS 10.7+ (deprecated 26.0), tvOS 9.0+ (deprecated 26.0), visionOS 1.0+ (deprecated 26.0)

```swift
var timeRange: CMTimeRange { get set }
```

## Discussion

If the time range is invalid, the video compositor ignores it.

## See Also

### Configuring the instructions

- [`backgroundColor`](backgroundcolor.md) — The background color of the composition. *(deprecated)*
- [`layerInstructions`](layerinstructions.md) — Instructions that specify how to layer and compose video frames from source tracks. *(deprecated)*
- [`enablePostProcessing`](enablepostprocessing.md) — A Boolean value that indicates whether the instruction requires post processing. *(deprecated)*
