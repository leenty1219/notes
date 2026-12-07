---
title: "pictureInPictureDelegate"
path: /documentation/avkit/avplayerview/pictureinpicturedelegate
url: https://developer.apple.com/documentation/avkit/avplayerview/pictureinpicturedelegate
kind: property
module: AVKit
platforms: "macOS 10.15+"
---

# pictureInPictureDelegate

*Instance Property*

The Picture in Picture delegate object.

**Availability:** macOS 10.15+

```swift
weak var pictureInPictureDelegate: (any AVPlayerViewPictureInPictureDelegate)? { get set }
```

## See Also

### Configuring picture in picture

- [`allowsPictureInPicturePlayback`](allowspictureinpictureplayback.md) — A Boolean value that determines whether the player view allows Picture in Picture playback.
- [`AVPlayerViewPictureInPictureDelegate`](../avplayerviewpictureinpicturedelegate.md) — A protocol that defines the methods to implement to respond to Picture in Picture playback events.
