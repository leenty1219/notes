---
title: "segmentConfigurations"
path: /documentation/avfoundation/avassettrackplan/segmentconfigurations
url: https://developer.apple.com/documentation/avfoundation/avassettrackplan/segmentconfigurations
kind: property
module: AVFoundation
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+"
---

# segmentConfigurations

*Instance Property*

Array of AVPlannedSegmentConfigurations, each element specifying the configuration of a planned segment, ordered in output PTS order.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+

```swift
var segmentConfigurations: [AVPlannedSegmentConfiguration] { get }
```

## See Also

### Inspecting the track plan

- [`mediaType`](mediatype.md) — The media type of this track.
- [`assemblyTrackID`](assemblytrackid.md) — This is the track ID of this track when it is included in the assemblyComposition the planner passes to the completion handler to assemble all planned segments of all tracks into a single AVComposition.
