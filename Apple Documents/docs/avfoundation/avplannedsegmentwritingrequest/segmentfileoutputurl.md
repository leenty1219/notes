---
title: "segmentFileOutputURL"
path: /documentation/avfoundation/avplannedsegmentwritingrequest/segmentfileoutputurl
url: https://developer.apple.com/documentation/avfoundation/avplannedsegmentwritingrequest/segmentfileoutputurl
kind: property
module: AVFoundation
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+"
---

# segmentFileOutputURL

*Instance Property*

The URL of the file where this incremental segment should be written to.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+

```swift
var segmentFileOutputURL: URL { get }
```

## Discussion

AVAssetWritingPlanner will request each incremental segment to be written to a different file. If the file already exists from a previous session, the client should delete it to allow the subsequent asset writer session to succeed.

## See Also

### Inspecting the request

- [`timeRange`](timerange.md) — The PTS range for this segment.
- [`progress`](progress.md) — The current progress for the track identified by assemblyTrackID.
- [`assemblyTrackID`](assemblytrackid.md) — The trackID identifies which track should be written to this segment file. This is the same track ID in the AVAssetTrackPlan object. This is also the trackID the AVAssetWritingPlanner uses to build the assembled AVComposition before it c...
