---
title: "canInsert(_:after:)"
path: /documentation/avfoundation/avqueueplayer/caninsert(_:after:)
url: https://developer.apple.com/documentation/avfoundation/avqueueplayer/caninsert(_:after:)
kind: method
module: AVFoundation
platforms: "iOS 4.1+, iPadOS 4.1+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# canInsert(_:after:)

*Instance Method*

Returns a Boolean value that indicates whether you can insert a player item into the player’s queue.

**Availability:** iOS 4.1+, iPadOS 4.1+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
nonisolated func canInsert(_ item: AVPlayerItem, after afterItem: AVPlayerItem?) -> Bool
```

## Parameters

- `item`: The player item to insert.
- `afterItem`: The player item in the queue to follow. Pass `nil` to test if you can append the item to the queue.

## Return Value

[`true`](../../swift/true.md) if `item` can be appended to the queue, otherwise [`false`](../../swift/false.md).

## Discussion

Adding the same item to a player at more than one position in the queue isn’t supported.

## See Also

### Managing the player queue

- [`items()`](items().md) — Returns an array of the currently enqueued items.
- [`advanceToNextItem()`](advancetonextitem().md) — Ends playback of the current item and starts playback of the next item in the player’s queue.
- [`insert(_:after:)`](insert(__after_)~2f0901.md) — Inserts a player item after another player item in the queue.
- [`remove(_:)`](remove(__)~429b14.md) — Removes a given player item from the queue.
- [`removeAllItems()`](removeallitems().md) — Removes all player items from the queue.
