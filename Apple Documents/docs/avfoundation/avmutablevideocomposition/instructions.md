---
title: "instructions"
path: /documentation/avfoundation/avmutablevideocomposition/instructions
url: https://developer.apple.com/documentation/avfoundation/avmutablevideocomposition/instructions
kind: property
module: AVFoundation
platforms: "iOS 4.0+ (deprecated 26.0), iPadOS 4.0+ (deprecated 26.0), Mac Catalyst 13.1+ (deprecated 26.0), macOS 10.7+ (deprecated 26.0), tvOS 9.0+ (deprecated 26.0), visionOS 1.0+ (deprecated 26.0)"
---

# instructions

*Instance Property*

The video composition instructions.

**Availability:** iOS 4.0+ (deprecated 26.0), iPadOS 4.0+ (deprecated 26.0), Mac Catalyst 13.1+ (deprecated 26.0), macOS 10.7+ (deprecated 26.0), tvOS 9.0+ (deprecated 26.0), visionOS 1.0+ (deprecated 26.0)

```swift
var instructions: [any AVVideoCompositionInstructionProtocol] { get set }
```

## Discussion

The array contains instances of [`AVVideoCompositionInstruction`](../avvideocompositioninstruction-swift.class.md). For the first instruction in the array, `timeRange.start` must be less than or equal to the earliest time for which playback or other processing will be attempted (typically `kCMTimeZero`). For subsequent instructions, `timeRange.start` must be equal to the prior instruction’s end time. The end time of the last instruction must be greater than or equal to the latest time for which playback or other processing will be attempted (typically be the duration of the asset with which the instance of `AVVideoComposition` is associated).

## See Also

### Specifying composition instructions

- [`AVVideoCompositionInstructionProtocol`](../avvideocompositioninstructionprotocol.md) — A protocol that defines the interface for a video composition instruction.
