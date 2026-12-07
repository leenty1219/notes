---
title: "AVVideoCompositionValidationHandling"
path: /documentation/avfoundation/avvideocompositionvalidationhandling
url: https://developer.apple.com/documentation/avfoundation/avvideocompositionvalidationhandling
kind: protocol
module: AVFoundation
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+"
---

# AVVideoCompositionValidationHandling

*Protocol*

Methods you can implement to indicate whether validation of a video composition should continue after specific errors are found.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+

```swift
protocol AVVideoCompositionValidationHandling : NSObjectProtocol
```

## Overview

You might chose to stop validation after particular errors have been found so as to avoid unnecessary subsequent processing following an eror from which there is no suitable recovery.

## Topics

### Configuring validation methods

- [`videoComposition(_:shouldContinueValidatingAfterFindingInvalidValueForKey:)`](avvideocompositionvalidationhandling/videocomposition(__shouldcontinuevalidatingafterfindinginvalidvalueforkey_)~43fd1c.md) — Reports that a key that has an invalid value.
- [`videoComposition(_:shouldContinueValidatingAfterFindingEmptyTimeRange:)`](avvideocompositionvalidationhandling/videocomposition(__shouldcontinuevalidatingafterfindingemptytimerange_)~01fc07.md) — Reports a time range that has no corresponding video composition instruction.
- [`videoComposition(_:shouldContinueValidatingAfterFindingInvalidTimeRangeIn:)`](avvideocompositionvalidationhandling/videocomposition(__shouldcontinuevalidatingafterfindinginvalidtimerangein_)~85952b.md) — Reports a video composition instruction with a time range that is invalid.
- [`videoComposition(_:shouldContinueValidatingAfterFindingInvalidTrackIDIn:layerInstruction:asset:)`](avvideocompositionvalidationhandling/videocomposition(__shouldcontinuevalidatingafterfindinginvalidtrackidin_layerinstruction_asset_)~049b20.md) — Reports a video composition layer instruction that does not correspond to the track ID used for the composition’s animation or to a track of the asset.

## Relationships

### Inherits From

- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Validating the time range

- [`isValid(for:assetDuration:timeRange:validationDelegate:)`](avvideocomposition/isvalid(for_assetduration_timerange_validationdelegate_)~f5a266.md) — Indicates whether the time ranges of the composition’s instructions conform to validation requirements.
- [`determineValidity(for:timeRange:validationDelegate:completionHandler:)`](avvideocomposition/determinevalidity(for_timerange_validationdelegate_completionhandler_)~31dd21.md) — Determines whether the time ranges of the composition’s instructions conform to validation requirements. *(deprecated)*
- [`isValid(for:timeRange:validationDelegate:)`](avvideocomposition/isvalid(for_timerange_validationdelegate_)~c94386.md) — Indicates whether the time ranges of the composition’s instructions conform to validation requirements. *(deprecated)*
