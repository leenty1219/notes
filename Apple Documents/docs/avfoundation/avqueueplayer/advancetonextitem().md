---
title: "advanceToNextItem()"
path: /documentation/avfoundation/avqueueplayer/advancetonextitem()
url: https://developer.apple.com/documentation/avfoundation/avqueueplayer/advancetonextitem()
kind: method
module: AVFoundation
platforms: "iOS 4.1+, iPadOS 4.1+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# advanceToNextItem()

*Instance Method*

Ends playback of the current item and starts playback of the next item in the player’s queue.

**Availability:** iOS 4.1+, iPadOS 4.1+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
nonisolated func advanceToNextItem()
```

## Discussion

Calling this method also removes the current item from the play queue.

## See Also

### Managing the player queue

- [`items()`](items().md) — Returns an array of the currently enqueued items.
- [`canInsert(_:after:)`](caninsert(__after_)~84d589.md) — Returns a Boolean value that indicates whether you can insert a player item into the player’s queue.
- [`insert(_:after:)`](insert(__after_)~2f0901.md) — Inserts a player item after another player item in the queue.
- [`remove(_:)`](remove(__)~429b14.md) — Removes a given player item from the queue.
- [`removeAllItems()`](removeallitems().md) — Removes all player items from the queue.
