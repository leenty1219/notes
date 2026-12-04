---
title: "playerWithPlayerItem:"
path: /documentation/avfoundation/avplayer/playerwithplayeritem:
url: https://developer.apple.com/documentation/avfoundation/avplayer/playerwithplayeritem:
kind: method
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# playerWithPlayerItem:

*Type Method*

Returns a new player initialized to play the specified player item.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```occ
+ (instancetype) playerWithPlayerItem:(AVPlayerItem *) item;
```

## Parameters

- `item`: The player item to play.

## Return Value

A new player initialized to play `item`.

## See Also

### Creating a player

- [`playerWithURL:`](playerwithurl_~fd3ce9.md) — Returns a new player to play a single audiovisual resource referenced by a given URL.
- [`init(url:)`](init(url_)-87cxx~51b774.md) — Creates a new player to play a single audiovisual resource referenced by a given URL.
- [`init(playerItem:)`](init(playeritem_)~fbb30d.md) — Creates a new player to play the specified player item.
- [`init()`](init().md) — Creates a player object.
