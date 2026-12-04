---
title: "isPlaybackBufferEmpty"
path: /documentation/avfoundation/avplayeritem/isplaybackbufferempty
url: https://developer.apple.com/documentation/avfoundation/avplayeritem/isplaybackbufferempty
kind: property
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# isPlaybackBufferEmpty

*Instance Property*

A Boolean value that indicates whether playback has consumed all buffered media and that playback will stall or end.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
nonisolated var isPlaybackBufferEmpty: Bool { get }
```

## See Also

### Determining buffering status

- [`isPlaybackLikelyToKeepUp`](isplaybacklikelytokeepup.md) — A Boolean value that indicates whether the item will likely play through without stalling.
- [`isPlaybackBufferFull`](isplaybackbufferfull.md) — A Boolean value that indicates whether the internal media buffer is full and that further I/O is suspended.
