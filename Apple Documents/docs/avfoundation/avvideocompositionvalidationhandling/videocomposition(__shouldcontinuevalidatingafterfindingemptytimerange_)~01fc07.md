---
title: "videoComposition(_:shouldContinueValidatingAfterFindingEmptyTimeRange:)"
path: /documentation/avfoundation/avvideocompositionvalidationhandling/videocomposition(_:shouldcontinuevalidatingafterfindingemptytimerange:)
url: https://developer.apple.com/documentation/avfoundation/avvideocompositionvalidationhandling/videocomposition(_:shouldcontinuevalidatingafterfindingemptytimerange:)
kind: method
module: AVFoundation
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+"
---

# videoComposition(_:shouldContinueValidatingAfterFindingEmptyTimeRange:)

*Instance Method*

Reports a time range that has no corresponding video composition instruction.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+

```swift
optional func videoComposition(_ videoComposition: AVVideoComposition, shouldContinueValidatingAfterFindingEmptyTimeRange timeRange: CMTimeRange) -> Bool
```

## Parameters

- `videoComposition`: The video composition being validated.
- `timeRange`: The time range that has no corresponding video composition instruction.

## Return Value

[`true`](../../swift/true.md) if the video composition should continue validation in order to report additional problems that may exist, otherwise [`false`](../../swift/false.md).

## See Also

### Configuring validation methods

- [`videoComposition(_:shouldContinueValidatingAfterFindingInvalidValueForKey:)`](videocomposition(__shouldcontinuevalidatingafterfindinginvalidvalueforkey_)~43fd1c.md) — Reports that a key that has an invalid value.
- [`videoComposition(_:shouldContinueValidatingAfterFindingInvalidTimeRangeIn:)`](videocomposition(__shouldcontinuevalidatingafterfindinginvalidtimerangein_)~85952b.md) — Reports a video composition instruction with a time range that is invalid.
- [`videoComposition(_:shouldContinueValidatingAfterFindingInvalidTrackIDIn:layerInstruction:asset:)`](videocomposition(__shouldcontinuevalidatingafterfindinginvalidtrackidin_layerinstruction_asset_)~049b20.md) — Reports a video composition layer instruction that does not correspond to the track ID used for the composition’s animation or to a track of the asset.
