---
title: "isPlaybackBufferFull"
path: /documentation/avfoundation/avplayeritem/isplaybackbufferfull
url: https://developer.apple.com/documentation/avfoundation/avplayeritem/isplaybackbufferfull
kind: property
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# isPlaybackBufferFull

*Instance Property*

A Boolean value that indicates whether the internal media buffer is full and that further I/O is suspended.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
nonisolated var isPlaybackBufferFull: Bool { get }
```

## Discussion

Despite the playback buffer reaching capacity there might not exist sufficient statistical data to support a [`isPlaybackLikelyToKeepUp`](isplaybacklikelytokeepup.md) prediction of [`true`](../../swift/true.md).

## See Also

### Determining buffering status

- [`isPlaybackLikelyToKeepUp`](isplaybacklikelytokeepup.md) — A Boolean value that indicates whether the item will likely play through without stalling.
- [`isPlaybackBufferEmpty`](isplaybackbufferempty.md) — A Boolean value that indicates whether playback has consumed all buffered media and that playback will stall or end.
