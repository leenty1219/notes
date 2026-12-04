---
title: "insert(_:after:)"
path: /documentation/avfoundation/avqueueplayer/insert(_:after:)
url: https://developer.apple.com/documentation/avfoundation/avqueueplayer/insert(_:after:)
kind: method
module: AVFoundation
platforms: "iOS 4.1+, iPadOS 4.1+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# insert(_:after:)

*Instance Method*

Inserts a player item after another player item in the queue.

**Availability:** iOS 4.1+, iPadOS 4.1+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
nonisolated func insert(_ item: AVPlayerItem, after afterItem: AVPlayerItem?)
```

## Parameters

- `item`: The item to insert into the queue.
- `afterItem`: The player item in the queue to follow. Pass `nil` to append the item to the queue.

## See Also

### Managing the player queue

- [`items()`](items().md) — Returns an array of the currently enqueued items.
- [`advanceToNextItem()`](advancetonextitem().md) — Ends playback of the current item and starts playback of the next item in the player’s queue.
- [`canInsert(_:after:)`](caninsert(__after_)~84d589.md) — Returns a Boolean value that indicates whether you can insert a player item into the player’s queue.
- [`remove(_:)`](remove(__)~429b14.md) — Removes a given player item from the queue.
- [`removeAllItems()`](removeallitems().md) — Removes all player items from the queue.
