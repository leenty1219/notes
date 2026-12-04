---
title: "segments"
path: /documentation/avfoundation/avplayeritemintegratedtimelinesnapshot/segments
url: https://developer.apple.com/documentation/avfoundation/avplayeritemintegratedtimelinesnapshot/segments
kind: property
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# segments

*Instance Property*

The segments for this snapshot.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
var segments: [AVPlayerItemSegment] { get }
```

## Discussion

The system presents segments in chronological order, contiguous from the previous element, and non-overlapping.

## See Also

### Inspecting the snapshot

- [`duration`](duration.md) — The total duration of the primary item and scheduled interstitial events.
- [`currentSegment`](currentsegment.md) — The currently playing segment.
- [`AVPlayerItemSegment`](../avplayeritemsegment.md) — An immutable object that represents a segment of time on the integrated timeline.
- [`currentTime`](currenttime.md) — The current time on the integrated timeline when the system created the snapshot.
- [`currentDate`](currentdate.md) — The current date on the integrated timeline when the system created the snapshot.
