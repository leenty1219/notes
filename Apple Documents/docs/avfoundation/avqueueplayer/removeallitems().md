---
title: "removeAllItems()"
path: /documentation/avfoundation/avqueueplayer/removeallitems()
url: https://developer.apple.com/documentation/avfoundation/avqueueplayer/removeallitems()
kind: method
module: AVFoundation
platforms: "iOS 4.1+, iPadOS 4.1+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# removeAllItems()

*Instance Method*

Removes all player items from the queue.

**Availability:** iOS 4.1+, iPadOS 4.1+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
nonisolated func removeAllItems()
```

## Discussion

Calling this method removes all currently enqueued player items and stops playback.

## See Also

### Managing the player queue

- [`items()`](items().md) — Returns an array of the currently enqueued items.
- [`advanceToNextItem()`](advancetonextitem().md) — Ends playback of the current item and starts playback of the next item in the player’s queue.
- [`canInsert(_:after:)`](caninsert(__after_)~84d589.md) — Returns a Boolean value that indicates whether you can insert a player item into the player’s queue.
- [`insert(_:after:)`](insert(__after_)~2f0901.md) — Inserts a player item after another player item in the queue.
- [`remove(_:)`](remove(__)~429b14.md) — Removes a given player item from the queue.
