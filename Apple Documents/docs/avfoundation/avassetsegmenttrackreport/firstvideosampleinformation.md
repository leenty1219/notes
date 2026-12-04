---
title: "firstVideoSampleInformation"
path: /documentation/avfoundation/avassetsegmenttrackreport/firstvideosampleinformation
url: https://developer.apple.com/documentation/avfoundation/avassetsegmenttrackreport/firstvideosampleinformation
kind: property
module: AVFoundation
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+"
---

# firstVideoSampleInformation

*Instance Property*

Information about the first video sample in a track.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+

```swift
var firstVideoSampleInformation: AVAssetSegmentReportSampleInformation? { get }
```

## Discussion

The value is `nil` if this track isn’t a video track, or if sample information isn’t available.

## See Also

### Inspecting a report

- [`trackID`](trackid.md) — A persistent unique identifier for a track.
- [`mediaType`](mediatype.md) — The type of media a track contains.
- [`duration`](duration.md) — The duration of a track.
- [`earliestPresentationTimeStamp`](earliestpresentationtimestamp.md) — The earliest presentation timestamp (PTS) for this track.
- [`AVAssetSegmentReportSampleInformation`](../avassetsegmentreportsampleinformation.md) — An object that provides information about sample data in a track.
