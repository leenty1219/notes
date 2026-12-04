---
title: "playerWithURL:"
path: /documentation/avfoundation/avplayer/playerwithurl:
url: https://developer.apple.com/documentation/avfoundation/avplayer/playerwithurl:
kind: method
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# playerWithURL:

*Type Method*

Returns a new player to play a single audiovisual resource referenced by a given URL.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```occ
+ (instancetype) playerWithURL:(NSURL *) URL;
```

## Parameters

- `URL`: A URL that identifies an audiovisual resource.

## Return Value

A new player initialized to play the audiovisual resource specified by `URL`.

## Discussion

This method implicitly creates an [`AVPlayerItem`](../avplayeritem.md) object. You can get the player item using [`currentItem`](currentitem.md).

## See Also

### Creating a player

- [`init(url:)`](init(url_)-87cxx~51b774.md) — Creates a new player to play a single audiovisual resource referenced by a given URL.
- [`playerWithPlayerItem:`](playerwithplayeritem_~2ebb06.md) — Returns a new player initialized to play the specified player item.
- [`init(playerItem:)`](init(playeritem_)~fbb30d.md) — Creates a new player to play the specified player item.
- [`init()`](init().md) — Creates a player object.
