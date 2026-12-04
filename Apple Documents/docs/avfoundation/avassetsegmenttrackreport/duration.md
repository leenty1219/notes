---
title: "duration"
path: /documentation/avfoundation/avassetsegmenttrackreport/duration
url: https://developer.apple.com/documentation/avfoundation/avassetsegmenttrackreport/duration
kind: property
module: AVFoundation
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+"
---

# duration

*Instance Property*

The duration of a track.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+

```swift
var duration: CMTime { get }
```

## Discussion

The value is [`invalid`](../../coremedia/cmtime/invalid.md) if there’s no information available.

## See Also

### Inspecting a report

- [`trackID`](trackid.md) — A persistent unique identifier for a track.
- [`mediaType`](mediatype.md) — The type of media a track contains.
- [`earliestPresentationTimeStamp`](earliestpresentationtimestamp.md) — The earliest presentation timestamp (PTS) for this track.
- [`firstVideoSampleInformation`](firstvideosampleinformation.md) — Information about the first video sample in a track.
- [`AVAssetSegmentReportSampleInformation`](../avassetsegmentreportsampleinformation.md) — An object that provides information about sample data in a track.
