---
title: "allowsPictureInPicturePlayback"
path: /documentation/avkit/avplayerview/allowspictureinpictureplayback
url: https://developer.apple.com/documentation/avkit/avplayerview/allowspictureinpictureplayback
kind: property
module: AVKit
platforms: "macOS 10.15+"
---

# allowsPictureInPicturePlayback

*Instance Property*

A Boolean value that determines whether the player view allows Picture in Picture playback.

**Availability:** macOS 10.15+

```swift
var allowsPictureInPicturePlayback: Bool { get set }
```

## Discussion

The default value is `false`.

## See Also

### Configuring picture in picture

- [`pictureInPictureDelegate`](pictureinpicturedelegate.md) — The Picture in Picture delegate object.
- [`AVPlayerViewPictureInPictureDelegate`](../avplayerviewpictureinpicturedelegate.md) — A protocol that defines the methods to implement to respond to Picture in Picture playback events.
