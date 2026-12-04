---
title: "videoApertureMode"
path: /documentation/avfoundation/avplayeritem/videoaperturemode
url: https://developer.apple.com/documentation/avfoundation/avplayeritem/videoaperturemode
kind: property
module: AVFoundation
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+"
---

# videoApertureMode

*Instance Property*

The video aperture mode to apply during playback.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+

```swift
nonisolated var videoApertureMode: AVVideoApertureMode { get set }
```

## Discussion

The default value for this property is [`cleanAperture`](../avvideoaperturemode/cleanaperture.md).

## See Also

### Configuring presentation

- [`presentationSize`](presentationsize.md) — The size at which the visual portion of the item is presented by the player.
- [`preferredMaximumResolution`](preferredmaximumresolution.md) — The desired maximum resolution of a video that is to be downloaded.
- [`AVVideoApertureMode`](../avvideoaperturemode.md) — A value that describes how a video is scaled or cropped.
