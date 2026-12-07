---
title: "replaceCurrentItem(with:)"
path: /documentation/avfoundation/avplayer/replacecurrentitem(with:)
url: https://developer.apple.com/documentation/avfoundation/avplayer/replacecurrentitem(with:)
kind: method
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# replaceCurrentItem(with:)

*Instance Method*

Replaces the current item with a new item.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
nonisolated func replaceCurrentItem(with item: AVPlayerItem?)
```

## Parameters

- `item`: The new item for the player object to play.

## Mentioned in

- [Controlling the transport behavior of a player](../controlling-the-transport-behavior-of-a-player.md)

## Discussion

The player item replacement occurs immediately and the item becomes the player’s [`currentItem`](currentitem.md). Calling this method with the player’s current player item has no effect.

Replacing the current item removes the previous item from the player’s queue. An item that plays an HTTP Live Streaming (HLS) asset stops requesting playlists and media segments when the player removes it.

## See Also

### Managing the player item

- [`currentItem`](currentitem.md) — The item for which the player is currently controlling playback.
