---
title: "videoComposition(_:shouldContinueValidatingAfterFindingInvalidTrackIDIn:layerInstruction:asset:)"
path: /documentation/avfoundation/avvideocompositionvalidationhandling/videocomposition(_:shouldcontinuevalidatingafterfindinginvalidtrackidin:layerinstruction:asset:)
url: https://developer.apple.com/documentation/avfoundation/avvideocompositionvalidationhandling/videocomposition(_:shouldcontinuevalidatingafterfindinginvalidtrackidin:layerinstruction:asset:)
kind: method
module: AVFoundation
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+"
---

# videoComposition(_:shouldContinueValidatingAfterFindingInvalidTrackIDIn:layerInstruction:asset:)

*Instance Method*

Reports a video composition layer instruction that does not correspond to the track ID used for the composition’s animation or to a track of the asset.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+

```swift
optional func videoComposition(_ videoComposition: AVVideoComposition, shouldContinueValidatingAfterFindingInvalidTrackIDIn videoCompositionInstruction: any AVVideoCompositionInstructionProtocol, layerInstruction: AVVideoCompositionLayerInstruction, asset: AVAsset) -> Bool
```

## Parameters

- `videoComposition`: The video composition being validated.
- `videoCompositionInstruction`: The video composition instruction.
- `layerInstruction`: The layer instruction.
- `asset`: The underlying asset.

## Return Value

[`true`](../../swift/true.md) if the video composition should continue validation in order to report additional problems that may exist, otherwise [`false`](../../swift/false.md).

## Discussion

The asset track is specified in the [`isValid(for:timeRange:validationDelegate:)`](../avvideocomposition/isvalid(for_timerange_validationdelegate_)~c94386.md) method.

## See Also

### Configuring validation methods

- [`videoComposition(_:shouldContinueValidatingAfterFindingInvalidValueForKey:)`](videocomposition(__shouldcontinuevalidatingafterfindinginvalidvalueforkey_)~43fd1c.md) — Reports that a key that has an invalid value.
- [`videoComposition(_:shouldContinueValidatingAfterFindingEmptyTimeRange:)`](videocomposition(__shouldcontinuevalidatingafterfindingemptytimerange_)~01fc07.md) — Reports a time range that has no corresponding video composition instruction.
- [`videoComposition(_:shouldContinueValidatingAfterFindingInvalidTimeRangeIn:)`](videocomposition(__shouldcontinuevalidatingafterfindinginvalidtimerangein_)~85952b.md) — Reports a video composition instruction with a time range that is invalid.
