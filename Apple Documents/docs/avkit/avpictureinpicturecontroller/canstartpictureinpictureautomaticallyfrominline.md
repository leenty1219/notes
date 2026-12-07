---
title: "canStartPictureInPictureAutomaticallyFromInline"
path: /documentation/avkit/avpictureinpicturecontroller/canstartpictureinpictureautomaticallyfrominline
url: https://developer.apple.com/documentation/avkit/avpictureinpicturecontroller/canstartpictureinpictureautomaticallyfrominline
kind: property
module: AVKit
platforms: "iOS 14.2+, iPadOS 14.2+, Mac Catalyst 14.2+, visionOS 1.0+"
---

# canStartPictureInPictureAutomaticallyFromInline

*Instance Property*

A Boolean value that indicates whether Picture in Picture starts automatically when the controller embeds its content inline and the app transitions to the background.

**Availability:** iOS 14.2+, iPadOS 14.2+, Mac Catalyst 14.2+, visionOS 1.0+

```swift
var canStartPictureInPictureAutomaticallyFromInline: Bool { get set }
```

## Mentioned in

- [Adopting Picture in Picture for video calls](../adopting-picture-in-picture-for-video-calls.md)

## Discussion

Only set this value to `true` for content that you intend to be the user’s primary focus.

## See Also

### Controlling Picture in Picture playback

- [`canStopPictureInPicture`](canstoppictureinpicture.md) — A Boolean value that indicates whether Picture in Picture is active and is able to stop.
- [`startPictureInPicture()`](startpictureinpicture().md) — Starts Picture in Picture, if possible.
- [`stopPictureInPicture()`](stoppictureinpicture().md) — Stops Picture in Picture, if active.
- [`invalidatePlaybackState()`](invalidateplaybackstate().md) — Invalidates the controller’s current playback state and fetches the updated state from the sample buffer playback delegate object.
