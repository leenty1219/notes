---
title: "pause()"
path: /documentation/avfoundation/avplayer/pause()
url: https://developer.apple.com/documentation/avfoundation/avplayer/pause()
kind: method
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# pause()

*Instance Method*

Pauses playback of the current item.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
nonisolated func pause()
```

## Mentioned in

- [Controlling the transport behavior of a player](../controlling-the-transport-behavior-of-a-player.md)

## Discussion

Calling this method is the same as setting the [`rate`](rate.md) to `0.0`.

## See Also

### Controlling playback

- [`defaultRate`](defaultrate.md) — A default rate at which to begin playback.
- [`play()`](play().md) — Begins playback of the current item.
- [`rate`](rate.md) — The current playback rate.
- [`rateDidChangeNotification`](ratedidchangenotification.md) — A notification that a player posts when its rate changes.
- [`playheadReachedLiveEdge`](ratedidchangereason/playheadreachedliveedge.md) — Indicates that the player automatically switched the playback rate from > 1.0 back to 1.0 when the playhead reached the live edge during live streaming.
- [`reversePlaybackReachedStartOfSeekableRange`](ratedidchangereason/reverseplaybackreachedstartofseekablerange.md) — Indicates that the player automatically switched rate to 1.0 when the reverse playback reached start of seekable range. only for live.
