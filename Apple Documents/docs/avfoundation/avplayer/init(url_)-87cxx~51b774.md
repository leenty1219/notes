---
title: "init(url:)"
path: /documentation/avfoundation/avplayer/init(url:)-87cxx
url: https://developer.apple.com/documentation/avfoundation/avplayer/init(url:)-87cxx
kind: init
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# init(url:)

*Initializer*

Creates a new player to play a single audiovisual resource referenced by a given URL.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
nonisolated init(url URL: URL)
```

## Parameters

- `URL`: A URL that identifies an audiovisual resource.

## Return Value

A new player instance initialized to play the audiovisual resource specified by `URL`.

## Discussion

This method implicitly creates an [`AVPlayerItem`](../avplayeritem.md) object. You can get the player item using [`currentItem`](currentitem.md).

## See Also

### Creating a player

- [`init(playerItem:)`](init(playeritem_)~fbb30d.md) — Creates a new player to play the specified player item.
- [`init()`](init().md) — Creates a player object.
