---
title: "isPlaybackLikelyToKeepUp"
path: /documentation/avfoundation/avplayeritem/isplaybacklikelytokeepup
url: https://developer.apple.com/documentation/avfoundation/avplayeritem/isplaybacklikelytokeepup
kind: property
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# isPlaybackLikelyToKeepUp

*Instance Property*

A Boolean value that indicates whether the item will likely play through without stalling.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
nonisolated var isPlaybackLikelyToKeepUp: Bool { get }
```

## Discussion

This property communicates a prediction of playability. Factors considered in this prediction include I/O throughput and media decode performance. It is possible for `playbackLikelyToKeepUp` to indicate [`false`](../../swift/false.md) while the property [`isPlaybackBufferFull`](isplaybackbufferfull.md) indicates [`true`](../../swift/true.md). In this event the playback buffer has reached capacity but there isn’t the statistical data to support a prediction that playback is likely to keep up in the future. It is up to you to decide whether to continue media playback.

## See Also

### Determining buffering status

- [`isPlaybackBufferFull`](isplaybackbufferfull.md) — A Boolean value that indicates whether the internal media buffer is full and that further I/O is suspended.
- [`isPlaybackBufferEmpty`](isplaybackbufferempty.md) — A Boolean value that indicates whether playback has consumed all buffered media and that playback will stall or end.
