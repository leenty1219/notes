---
title: "stopPictureInPicture()"
path: /documentation/avkit/avpictureinpicturecontroller/stoppictureinpicture()
url: https://developer.apple.com/documentation/avkit/avpictureinpicturecontroller/stoppictureinpicture()
kind: method
module: AVKit
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+"
---

# stopPictureInPicture()

*Instance Method*

Stops Picture in Picture, if active.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+

```swift
func stopPictureInPicture()
```

## Discussion

Regardless of how Picture in Picture stops, the controller calls the delegate’s [`pictureInPictureControllerWillStopPictureInPicture(_:)`](../avpictureinpicturecontrollerdelegate/pictureinpicturecontrollerwillstoppictureinpicture(__)~7414cd.md) method. When the PiP animation completes, the controller finalizes the session by calling the delegate’s [`pictureInPictureControllerDidStopPictureInPicture(_:)`](../avpictureinpicturecontrollerdelegate/pictureinpicturecontrollerdidstoppictureinpicture(__)~d1c56f.md) method.

## See Also

### Controlling Picture in Picture playback

- [`canStopPictureInPicture`](canstoppictureinpicture.md) — A Boolean value that indicates whether Picture in Picture is active and is able to stop.
- [`canStartPictureInPictureAutomaticallyFromInline`](canstartpictureinpictureautomaticallyfrominline.md) — A Boolean value that indicates whether Picture in Picture starts automatically when the controller embeds its content inline and the app transitions to the background.
- [`startPictureInPicture()`](startpictureinpicture().md) — Starts Picture in Picture, if possible.
- [`invalidatePlaybackState()`](invalidateplaybackstate().md) — Invalidates the controller’s current playback state and fetches the updated state from the sample buffer playback delegate object.
