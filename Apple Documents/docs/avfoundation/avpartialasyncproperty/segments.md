---
title: "segments"
path: /documentation/avfoundation/avpartialasyncproperty/segments
url: https://developer.apple.com/documentation/avfoundation/avpartialasyncproperty/segments
kind: property
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# segments

*Type Property*

The time mappings from the track’s media samples to its timeline.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
static var segments: AVAsyncProperty<Root, [AVAssetTrackSegment]> { get }
```

## Discussion

Use the [`load(_:isolation:)`](../avasynchronouskeyvalueloading/load(__isolation_)~97ee9f.md) method to retrieve the property value.

## See Also

### Loading track segments

- [`loadSegment(forTrackTime:completionHandler:)`](../avassettrack/loadsegment(fortracktime_completionhandler_)~2dcdd0.md) — Loads a segment with a target time range that contains, or is closest to, the specified track time.
- [`loadSamplePresentationTime(forTrackTime:completionHandler:)`](../avassettrack/loadsamplepresentationtime(fortracktime_completionhandler_)~816b35.md) — Loads a sample presentation time that maps to the specified track time.
- [`AVAssetTrackSegment`](../avassettracksegment.md) — An object that represents a time range segment of an asset track.
