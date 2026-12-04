---
title: "startPictureInPicture()"
path: /documentation/avkit/avpictureinpicturecontroller/startpictureinpicture()
url: https://developer.apple.com/documentation/avkit/avpictureinpicturecontroller/startpictureinpicture()
kind: method
module: AVKit
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+"
---

# startPictureInPicture()

*Instance Method*

Starts Picture in Picture, if possible.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+

```swift
func startPictureInPicture()
```

## Mentioned in

- [Adopting Picture in Picture for video calls](../adopting-picture-in-picture-for-video-calls.md)

## Discussion

When you call this method and Picture in Picture (PiP) is possible, your delegate receives a call to its [`pictureInPictureControllerWillStartPictureInPicture(_:)`](../avpictureinpicturecontrollerdelegate/pictureinpicturecontrollerwillstartpictureinpicture(__)~ad6402.md) method. After a successful start, your delegate receives a call to the [`pictureInPictureControllerDidStartPictureInPicture(_:)`](../avpictureinpicturecontrollerdelegate/pictureinpicturecontrollerdidstartpictureinpicture(__)~2bccb9.md) method.

If PiP fails, your delegate receives a call to the [`pictureInPictureController(_:failedToStartPictureInPictureWithError:)`](../avpictureinpicturecontrollerdelegate/pictureinpicturecontroller(__failedtostartpictureinpicturewitherror_)~f4c878.md)method.

Whether you explicitly stop PiP, the user stops it through interaction, or the system stops it, your delegate receives a call to the [`pictureInPictureControllerWillStopPictureInPicture(_:)`](../avpictureinpicturecontrollerdelegate/pictureinpicturecontrollerwillstoppictureinpicture(__)~7414cd.md) method, followed by the [`pictureInPictureControllerDidStopPictureInPicture(_:)`](../avpictureinpicturecontrollerdelegate/pictureinpicturecontrollerdidstoppictureinpicture(__)~d1c56f.md) method after the PiP stop animation completes.

## See Also

### Controlling Picture in Picture playback

- [`canStopPictureInPicture`](canstoppictureinpicture.md) — A Boolean value that indicates whether Picture in Picture is active and is able to stop.
- [`canStartPictureInPictureAutomaticallyFromInline`](canstartpictureinpictureautomaticallyfrominline.md) — A Boolean value that indicates whether Picture in Picture starts automatically when the controller embeds its content inline and the app transitions to the background.
- [`stopPictureInPicture()`](stoppictureinpicture().md) — Stops Picture in Picture, if active.
- [`invalidatePlaybackState()`](invalidateplaybackstate().md) — Invalidates the controller’s current playback state and fetches the updated state from the sample buffer playback delegate object.
