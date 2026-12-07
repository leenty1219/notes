---
title: "remove(_:)"
path: /documentation/avfoundation/avqueueplayer/remove(_:)
url: https://developer.apple.com/documentation/avfoundation/avqueueplayer/remove(_:)
kind: method
module: AVFoundation
platforms: "iOS 4.1+, iPadOS 4.1+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# remove(_:)

*Instance Method*

Removes a given player item from the queue.

**Availability:** iOS 4.1+, iPadOS 4.1+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
nonisolated func remove(_ item: AVPlayerItem)
```

## Parameters

- `item`: The player item to remove from the queue.

## Discussion

If the item is currently playing, calling this method has the same effect as calling the [`advanceToNextItem()`](advancetonextitem().md) method.

## See Also

### Managing the player queue

- [`items()`](items().md) — Returns an array of the currently enqueued items.
- [`advanceToNextItem()`](advancetonextitem().md) — Ends playback of the current item and starts playback of the next item in the player’s queue.
- [`canInsert(_:after:)`](caninsert(__after_)~84d589.md) — Returns a Boolean value that indicates whether you can insert a player item into the player’s queue.
- [`insert(_:after:)`](insert(__after_)~2f0901.md) — Inserts a player item after another player item in the queue.
- [`removeAllItems()`](removeallitems().md) — Removes all player items from the queue.
