---
title: "compositionTrackSegmentWithTimeRange:"
path: /documentation/avfoundation/avcompositiontracksegment/compositiontracksegmentwithtimerange:
url: https://developer.apple.com/documentation/avfoundation/avcompositiontracksegment/compositiontracksegmentwithtimerange:
kind: method
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# compositionTrackSegmentWithTimeRange:

*Type Method*

Returns a new object that presents an empty composition track segment.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```occ
+ (instancetype) compositionTrackSegmentWithTimeRange:(CMTimeRange) timeRange;
```

## Parameters

- `timeRange`: The time range of the empty composition track segment.

## Return Value

A new composition track segment.

## See Also

### Creating a segment

- [`init(timeRange:)`](init(timerange_)~25e76c.md) — Creates an object that presents an empty composition track segment.
- [`compositionTrackSegmentWithURL:trackID:sourceTimeRange:targetTimeRange:`](compositiontracksegmentwithurl_trackid_sourcetimerange_targettimerange_~2be51c.md) — Returns a new an object that presents a segment of a media file that the specified URL references.
- [`init(url:trackID:sourceTimeRange:targetTimeRange:)`](init(url_trackid_sourcetimerange_targettimerange_)-4rc2g~5b9402.md) — Creates an object that presents a segment of a media file that the specified URL references.
