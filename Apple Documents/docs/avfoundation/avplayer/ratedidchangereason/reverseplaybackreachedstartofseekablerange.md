---
title: "reversePlaybackReachedStartOfSeekableRange"
path: /documentation/avfoundation/avplayer/ratedidchangereason/reverseplaybackreachedstartofseekablerange
url: https://developer.apple.com/documentation/avfoundation/avplayer/ratedidchangereason/reverseplaybackreachedstartofseekablerange
kind: property
module: AVFoundation
platforms: "iOS 26.4+, iPadOS 26.4+, Mac Catalyst 26.4+, macOS 26.4+, tvOS 26.4+, visionOS 26.4+, watchOS 26.4+"
---

# reversePlaybackReachedStartOfSeekableRange

*Type Property*

Indicates that the player automatically switched rate to 1.0 when the reverse playback reached start of seekable range. only for live.

**Availability:** iOS 26.4+, iPadOS 26.4+, Mac Catalyst 26.4+, macOS 26.4+, tvOS 26.4+, visionOS 26.4+, watchOS 26.4+

```swift
static let reversePlaybackReachedStartOfSeekableRange: AVPlayer.RateDidChangeReason
```

## See Also

### Controlling playback

- [`defaultRate`](../defaultrate.md) — A default rate at which to begin playback.
- [`play()`](../play().md) — Begins playback of the current item.
- [`pause()`](../pause().md) — Pauses playback of the current item.
- [`rate`](../rate.md) — The current playback rate.
- [`rateDidChangeNotification`](../ratedidchangenotification.md) — A notification that a player posts when its rate changes.
- [`playheadReachedLiveEdge`](playheadreachedliveedge.md) — Indicates that the player automatically switched the playback rate from > 1.0 back to 1.0 when the playhead reached the live edge during live streaming.
