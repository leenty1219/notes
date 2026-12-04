---
title: "duration"
path: /documentation/avfoundation/avplayeritemintegratedtimelinesnapshot/duration
url: https://developer.apple.com/documentation/avfoundation/avplayeritemintegratedtimelinesnapshot/duration
kind: property
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# duration

*Instance Property*

The total duration of the primary item and scheduled interstitial events.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
var duration: CMTime { get }
```

## Discussion

The duration property takes into account the interstitial event’s [`playoutLimit`](../avplayerinterstitialevent/playoutlimit.md) and [`resumptionOffset`](../avplayerinterstitialevent/resumptionoffset.md) values.

Before loading the duration of the primary item, the value of this property is [`invalid`](../../coremedia/cmtime/invalid.md). For livestreams, this value is [`indefinite`](../../coremedia/cmtime/indefinite.md).

## See Also

### Inspecting the snapshot

- [`currentSegment`](currentsegment.md) — The currently playing segment.
- [`segments`](segments.md) — The segments for this snapshot.
- [`AVPlayerItemSegment`](../avplayeritemsegment.md) — An immutable object that represents a segment of time on the integrated timeline.
- [`currentTime`](currenttime.md) — The current time on the integrated timeline when the system created the snapshot.
- [`currentDate`](currentdate.md) — The current date on the integrated timeline when the system created the snapshot.
