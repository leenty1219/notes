---
title: "assemblyTrackID"
path: /documentation/avfoundation/avplannedsegmentwritingrequest/assemblytrackid
url: https://developer.apple.com/documentation/avfoundation/avplannedsegmentwritingrequest/assemblytrackid
kind: property
module: AVFoundation
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+"
---

# assemblyTrackID

*Instance Property*

The trackID identifies which track should be written to this segment file. This is the same track ID in the AVAssetTrackPlan object. This is also the trackID the AVAssetWritingPlanner uses to build the assembled AVComposition before it calls the completion handler.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+

```swift
var assemblyTrackID: CMPersistentTrackID { get }
```

## See Also

### Inspecting the request

- [`timeRange`](timerange.md) — The PTS range for this segment.
- [`segmentFileOutputURL`](segmentfileoutputurl.md) — The URL of the file where this incremental segment should be written to.
- [`progress`](progress.md) — The current progress for the track identified by assemblyTrackID.
