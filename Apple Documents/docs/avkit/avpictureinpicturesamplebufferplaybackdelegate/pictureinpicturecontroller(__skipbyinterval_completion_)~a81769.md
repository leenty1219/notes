---
title: "pictureInPictureController(_:skipByInterval:completion:)"
path: /documentation/avkit/avpictureinpicturesamplebufferplaybackdelegate/pictureinpicturecontroller(_:skipbyinterval:completion:)
url: https://developer.apple.com/documentation/avkit/avpictureinpicturesamplebufferplaybackdelegate/pictureinpicturecontroller(_:skipbyinterval:completion:)
kind: method
module: AVKit
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+"
---

# pictureInPictureController(_:skipByInterval:completion:)

*Instance Method*

Tells the delegate that the user has requested skipping forward or backward by the indicated time interval.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+

```swift
func pictureInPictureController(_ pictureInPictureController: AVPictureInPictureController, skipByInterval skipInterval: CMTime, completion completionHandler: @escaping @Sendable () -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS*

```swift
func pictureInPictureController(_ pictureInPictureController: AVPictureInPictureController, skipByInterval skipInterval: CMTime) async
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS*

## Parameters

- `pictureInPictureController`: The Picture in Picture controller.
- `skipInterval`: A [`CMTime`](../../coremedia/cmtime.md) value that indicates the time interval by which to skip.
- `completionHandler`: You must call the completion handler whether your seek operation succeeds or fails. Failing to call the completion handler is an app error and leaves the user interface in a seeking state.

## Discussion

Your app’s implementation of this method may choose to seek by a different interval for efficiency reasons, such as seeking to a particular key frame or only allowing seeks that fall within the playable timeline.

> **Important**
>
>  Before calling the completion handler, ensure the seek operation is complete and the timebase reflects the current time and playback rate.

## See Also

### Responding to playback events

- [`pictureInPictureController(_:setPlaying:)`](pictureinpicturecontroller(__setplaying_)~fad572.md) — Tells the delegate that the user requested to begin or pause playback.
- [`pictureInPictureControllerTimeRangeForPlayback(_:)`](pictureinpicturecontrollertimerangeforplayback(__)~b12368.md) — Asks the delegate for the current playable time range.
- [`pictureInPictureControllerIsPlaybackPaused(_:)`](pictureinpicturecontrollerisplaybackpaused(__)~1a79a1.md) — Asks delegate to indicate whether the playback UI reflects a playing or paused state, regardless of the current playback rate.
- [`pictureInPictureController(_:didTransitionToRenderSize:)`](pictureinpicturecontroller(__didtransitiontorendersize_)~dd7038.md) — Tells the delegate when the system Picture in Picture window changes size.
- [`pictureInPictureControllerShouldProhibitBackgroundAudioPlayback(_:)`](pictureinpicturecontrollershouldprohibitbackgroundaudioplayback(__)~1c2bbf.md) — Asks the delegate whether to always prohibit background audio playback.
