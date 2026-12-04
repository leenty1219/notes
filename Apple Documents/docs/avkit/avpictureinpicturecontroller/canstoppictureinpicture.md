---
title: "canStopPictureInPicture"
path: /documentation/avkit/avpictureinpicturecontroller/canstoppictureinpicture
url: https://developer.apple.com/documentation/avkit/avpictureinpicturecontroller/canstoppictureinpicture
kind: property
module: AVKit
platforms: "tvOS 14.0+"
---

# canStopPictureInPicture

*Instance Property*

A Boolean value that indicates whether Picture in Picture is active and is able to stop.

**Availability:** tvOS 14.0+

```swift
var canStopPictureInPicture: Bool { get }
```

## Mentioned in

- [Adopting Picture in Picture in a custom player](../adopting-picture-in-picture-in-a-custom-player.md)

## Discussion

When this value is `true`, calling [`stopPictureInPicture()`](stoppictureinpicture().md) stops the active Picture in Picture session. Apps should update the state of UI that starts Picture in Picture when this property value changes.

Thie value is key-value observable.

## See Also

### Controlling Picture in Picture playback

- [`canStartPictureInPictureAutomaticallyFromInline`](canstartpictureinpictureautomaticallyfrominline.md) — A Boolean value that indicates whether Picture in Picture starts automatically when the controller embeds its content inline and the app transitions to the background.
- [`startPictureInPicture()`](startpictureinpicture().md) — Starts Picture in Picture, if possible.
- [`stopPictureInPicture()`](stoppictureinpicture().md) — Stops Picture in Picture, if active.
- [`invalidatePlaybackState()`](invalidateplaybackstate().md) — Invalidates the controller’s current playback state and fetches the updated state from the sample buffer playback delegate object.
