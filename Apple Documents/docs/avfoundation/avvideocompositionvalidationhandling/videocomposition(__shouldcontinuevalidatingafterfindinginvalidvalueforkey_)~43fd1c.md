---
title: "videoComposition(_:shouldContinueValidatingAfterFindingInvalidValueForKey:)"
path: /documentation/avfoundation/avvideocompositionvalidationhandling/videocomposition(_:shouldcontinuevalidatingafterfindinginvalidvalueforkey:)
url: https://developer.apple.com/documentation/avfoundation/avvideocompositionvalidationhandling/videocomposition(_:shouldcontinuevalidatingafterfindinginvalidvalueforkey:)
kind: method
module: AVFoundation
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+"
---

# videoComposition(_:shouldContinueValidatingAfterFindingInvalidValueForKey:)

*Instance Method*

Reports that a key that has an invalid value.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+

```swift
optional func videoComposition(_ videoComposition: AVVideoComposition, shouldContinueValidatingAfterFindingInvalidValueForKey key: String) -> Bool
```

## Parameters

- `videoComposition`: The video composition being validated.
- `key`: The key being validated.

## Return Value

[`true`](../../swift/true.md) if the video composition should continue validation in order to report additional problems that may exist, otherwise [`false`](../../swift/false.md).

## See Also

### Configuring validation methods

- [`videoComposition(_:shouldContinueValidatingAfterFindingEmptyTimeRange:)`](videocomposition(__shouldcontinuevalidatingafterfindingemptytimerange_)~01fc07.md) — Reports a time range that has no corresponding video composition instruction.
- [`videoComposition(_:shouldContinueValidatingAfterFindingInvalidTimeRangeIn:)`](videocomposition(__shouldcontinuevalidatingafterfindinginvalidtimerangein_)~85952b.md) — Reports a video composition instruction with a time range that is invalid.
- [`videoComposition(_:shouldContinueValidatingAfterFindingInvalidTrackIDIn:layerInstruction:asset:)`](videocomposition(__shouldcontinuevalidatingafterfindinginvalidtrackidin_layerinstruction_asset_)~049b20.md) — Reports a video composition layer instruction that does not correspond to the track ID used for the composition’s animation or to a track of the asset.
