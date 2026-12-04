---
title: "presentationSize"
path: /documentation/avfoundation/avplayeritem/presentationsize
url: https://developer.apple.com/documentation/avfoundation/avplayeritem/presentationsize
kind: property
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# presentationSize

*Instance Property*

The size at which the visual portion of the item is presented by the player.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
nonisolated var presentationSize: CGSize { get }
```

## Discussion

This property can be accessed at any time, but may return a value of `CGSizeZero` prior to the player item becoming ready to play. You can use key-value observing to obtain the player item’s valid presentation size as early as possible.

## See Also

### Configuring presentation

- [`preferredMaximumResolution`](preferredmaximumresolution.md) — The desired maximum resolution of a video that is to be downloaded.
- [`videoApertureMode`](videoaperturemode.md) — The video aperture mode to apply during playback.
- [`AVVideoApertureMode`](../avvideoaperturemode.md) — A value that describes how a video is scaled or cropped.
