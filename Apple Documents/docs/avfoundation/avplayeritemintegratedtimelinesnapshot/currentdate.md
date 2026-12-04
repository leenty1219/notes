---
title: "currentDate"
path: /documentation/avfoundation/avplayeritemintegratedtimelinesnapshot/currentdate
url: https://developer.apple.com/documentation/avfoundation/avplayeritemintegratedtimelinesnapshot/currentdate
kind: property
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# currentDate

*Instance Property*

The current date on the integrated timeline when the system created the snapshot.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
var currentDate: Date? { get }
```

## Discussion

This value is `nil` if playback doesn’t map to a date.

## See Also

### Inspecting the snapshot

- [`duration`](duration.md) — The total duration of the primary item and scheduled interstitial events.
- [`currentSegment`](currentsegment.md) — The currently playing segment.
- [`segments`](segments.md) — The segments for this snapshot.
- [`AVPlayerItemSegment`](../avplayeritemsegment.md) — An immutable object that represents a segment of time on the integrated timeline.
- [`currentTime`](currenttime.md) — The current time on the integrated timeline when the system created the snapshot.
