---
title: "compositionTrackSegmentWithURL:trackID:sourceTimeRange:targetTimeRange:"
path: /documentation/avfoundation/avcompositiontracksegment/compositiontracksegmentwithurl:trackid:sourcetimerange:targettimerange:
url: https://developer.apple.com/documentation/avfoundation/avcompositiontracksegment/compositiontracksegmentwithurl:trackid:sourcetimerange:targettimerange:
kind: method
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# compositionTrackSegmentWithURL:trackID:sourceTimeRange:targetTimeRange:

*Type Method*

Returns a new an object that presents a segment of a media file that the specified URL references.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```occ
+ (instancetype) compositionTrackSegmentWithURL:(NSURL *) URL trackID:(CMPersistentTrackID) trackID sourceTimeRange:(CMTimeRange) sourceTimeRange targetTimeRange:(CMTimeRange) targetTimeRange;
```

## Parameters

- `URL`: A URL of the source media file.
- `trackID`: The identifier of the track whose media this segment presents.
- `sourceTimeRange`: The time range of the track whose media this segment presents.
- `targetTimeRange`: The time range of the composition track to present the segment’s media.

## Return Value

A new composition track segment.

## See Also

### Creating a segment

- [`compositionTrackSegmentWithTimeRange:`](compositiontracksegmentwithtimerange_~3ea737.md) — Returns a new object that presents an empty composition track segment.
- [`init(timeRange:)`](init(timerange_)~25e76c.md) — Creates an object that presents an empty composition track segment.
- [`init(url:trackID:sourceTimeRange:targetTimeRange:)`](init(url_trackid_sourcetimerange_targettimerange_)-4rc2g~5b9402.md) — Creates an object that presents a segment of a media file that the specified URL references.
