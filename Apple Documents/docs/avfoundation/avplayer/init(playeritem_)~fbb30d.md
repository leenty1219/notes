---
title: "init(playerItem:)"
path: /documentation/avfoundation/avplayer/init(playeritem:)
url: https://developer.apple.com/documentation/avfoundation/avplayer/init(playeritem:)
kind: init
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# init(playerItem:)

*Initializer*

Creates a new player to play the specified player item.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
nonisolated init(playerItem item: AVPlayerItem?)
```

## Parameters

- `item`: The player item to play.

## Return Value

A new player initialized to play `item`.

## See Also

### Creating a player

- [`init(url:)`](init(url_)-87cxx~51b774.md) — Creates a new player to play a single audiovisual resource referenced by a given URL.
- [`init()`](init().md) — Creates a player object.
