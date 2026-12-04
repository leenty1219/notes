---
title: "segment(forTrackTime:)"
path: /documentation/avfoundation/avcompositiontrack/segment(fortracktime:)
url: https://developer.apple.com/documentation/avfoundation/avcompositiontrack/segment(fortracktime:)
kind: method
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# segment(forTrackTime:)

*Instance Method*

Returns a segment whose target time range contains, or is closest to, the specified track time.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
func segment(forTrackTime trackTime: CMTime) -> AVCompositionTrackSegment?
```

## Parameters

- `trackTime`: The track time of the segment to return.

## Return Value

The [`AVCompositionTrackSegment`](../avcompositiontracksegment.md) associated with the track time.

## See Also

### Accessing track segments

- [`segments`](segments.md) — The time mappings from the track’s media samples to its timeline.
