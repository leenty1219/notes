---
title: "canPlayFastForward"
path: /documentation/avfoundation/avplayeritem/canplayfastforward
url: https://developer.apple.com/documentation/avfoundation/avplayeritem/canplayfastforward
kind: property
module: AVFoundation
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# canPlayFastForward

*Instance Property*

A Boolean value that indicates whether the item can play at fast-forward rates.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
nonisolated var canPlayFastForward: Bool { get }
```

## Discussion

This property is `true` when an item can play at rates greater than `2.0`. Every item with a status of [`AVPlayerItem.Status.readyToPlay`](status-swift.enum/readytoplay.md) plays at rates between `1.0` and `2.0`, inclusive, even when this property is `false`.

## See Also

### Determining playback capabilities

- [`canPlayReverse`](canplayreverse.md) — A Boolean value that indicates whether the item can play in reverse.
- [`canPlayFastReverse`](canplayfastreverse.md) — A Boolean value that indicates whether the item can be quickly reversed.
- [`canPlaySlowForward`](canplayslowforward.md) — A Boolean value that indicates whether the item can play slower than normal.
- [`canPlaySlowReverse`](canplayslowreverse.md) — A Boolean value that indicates whether the item can play slowly backward.
