---
title: "queuePlayerWithItems:"
path: /documentation/avfoundation/avqueueplayer/queueplayerwithitems:
url: https://developer.apple.com/documentation/avfoundation/avqueueplayer/queueplayerwithitems:
kind: method
module: AVFoundation
platforms: "iOS 4.1+, iPadOS 4.1+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# queuePlayerWithItems:

*Type Method*

Returns an object that plays a queue of items.

**Availability:** iOS 4.1+, iPadOS 4.1+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```occ
+ (instancetype) queuePlayerWithItems:(NSArray<AVPlayerItem *> *) items;
```

## Parameters

- `items`: An array of [`AVPlayerItem`](../avplayeritem.md) objects with which to initially populate the player’s queue.

## Return Value

A new queue player.

## See Also

### Creating a queue player

- [`init(items:)`](init(items_)~a59d7f.md) — Creates an object that plays a queue of items.
