---
title: "rate"
path: /documentation/avfoundation/avplayer/rate
url: https://developer.apple.com/documentation/avfoundation/avplayer/rate
kind: property
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# rate

*Instance Property*

The current playback rate.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
nonisolated var rate: Float { get set }
```

## Mentioned in

- [Controlling the transport behavior of a player](../controlling-the-transport-behavior-of-a-player.md)
- [Observing playback state in SwiftUI](../observing-playback-state-in-swiftui.md)

## See Also

### Controlling playback

- [`defaultRate`](defaultrate.md) — A default rate at which to begin playback.
- [`play()`](play().md) — Begins playback of the current item.
- [`pause()`](pause().md) — Pauses playback of the current item.
- [`rateDidChangeNotification`](ratedidchangenotification.md) — A notification that a player posts when its rate changes.
- [`playheadReachedLiveEdge`](ratedidchangereason/playheadreachedliveedge.md) — Indicates that the player automatically switched the playback rate from > 1.0 back to 1.0 when the playhead reached the live edge during live streaming.
- [`reversePlaybackReachedStartOfSeekableRange`](ratedidchangereason/reverseplaybackreachedstartofseekablerange.md) — Indicates that the player automatically switched rate to 1.0 when the reverse playback reached start of seekable range. only for live.
