---
title: "invalidatePlaybackState()"
path: /documentation/avkit/avpictureinpicturecontroller/invalidateplaybackstate()
url: https://developer.apple.com/documentation/avkit/avpictureinpicturecontroller/invalidateplaybackstate()
kind: method
module: AVKit
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+"
---

# invalidatePlaybackState()

*Instance Method*

Invalidates the controller’s current playback state and fetches the updated state from the sample buffer playback delegate object.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+

```swift
func invalidatePlaybackState()
```

## Discussion

Call this method whenever you start or pause playback and when the underlying content duration changes.

## See Also

### Controlling Picture in Picture playback

- [`canStopPictureInPicture`](canstoppictureinpicture.md) — A Boolean value that indicates whether Picture in Picture is active and is able to stop.
- [`canStartPictureInPictureAutomaticallyFromInline`](canstartpictureinpictureautomaticallyfrominline.md) — A Boolean value that indicates whether Picture in Picture starts automatically when the controller embeds its content inline and the app transitions to the background.
- [`startPictureInPicture()`](startpictureinpicture().md) — Starts Picture in Picture, if possible.
- [`stopPictureInPicture()`](stoppictureinpicture().md) — Stops Picture in Picture, if active.
