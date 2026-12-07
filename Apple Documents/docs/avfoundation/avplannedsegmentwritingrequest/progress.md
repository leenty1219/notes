---
title: "progress"
path: /documentation/avfoundation/avplannedsegmentwritingrequest/progress
url: https://developer.apple.com/documentation/avfoundation/avplannedsegmentwritingrequest/progress
kind: property
module: AVFoundation
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+"
---

# progress

*Instance Property*

The current progress for the track identified by assemblyTrackID.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+

```swift
var progress: Float { get }
```

## Discussion

Returns a float value between 0.0 and 1.0 representing the percentage of duration completed for this track. This value is updated as segments are completed.

## See Also

### Inspecting the request

- [`timeRange`](timerange.md) — The PTS range for this segment.
- [`segmentFileOutputURL`](segmentfileoutputurl.md) — The URL of the file where this incremental segment should be written to.
- [`assemblyTrackID`](assemblytrackid.md) — The trackID identifies which track should be written to this segment file. This is the same track ID in the AVAssetTrackPlan object. This is also the trackID the AVAssetWritingPlanner uses to build the assembled AVComposition before it c...
