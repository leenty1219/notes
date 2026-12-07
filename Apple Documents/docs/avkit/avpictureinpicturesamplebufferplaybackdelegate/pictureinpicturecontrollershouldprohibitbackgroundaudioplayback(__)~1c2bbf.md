---
title: "pictureInPictureControllerShouldProhibitBackgroundAudioPlayback(_:)"
path: /documentation/avkit/avpictureinpicturesamplebufferplaybackdelegate/pictureinpicturecontrollershouldprohibitbackgroundaudioplayback(_:)
url: https://developer.apple.com/documentation/avkit/avpictureinpicturesamplebufferplaybackdelegate/pictureinpicturecontrollershouldprohibitbackgroundaudioplayback(_:)
kind: method
module: AVKit
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+"
---

# pictureInPictureControllerShouldProhibitBackgroundAudioPlayback(_:)

*Instance Method*

Asks the delegate whether to always prohibit background audio playback.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+

```swift
optional func pictureInPictureControllerShouldProhibitBackgroundAudioPlayback(_ pictureInPictureController: AVPictureInPictureController) -> Bool
```

## Parameters

- `pictureInPictureController`: The Picture in Picture controller instance.

## Return Value

`true` if the delegate prohibits background audio playback; otherwise, `false`.

## Discussion

If you implement this method, the system calls it once for each invocation of [`invalidatePlaybackState()`](../avpictureinpicturecontroller/invalidateplaybackstate().md) to determine whether to prohibit audio playback when the Picture in Picture window is in the background.

## See Also

### Responding to playback events

- [`pictureInPictureController(_:setPlaying:)`](pictureinpicturecontroller(__setplaying_)~fad572.md) — Tells the delegate that the user requested to begin or pause playback.
- [`pictureInPictureControllerTimeRangeForPlayback(_:)`](pictureinpicturecontrollertimerangeforplayback(__)~b12368.md) — Asks the delegate for the current playable time range.
- [`pictureInPictureControllerIsPlaybackPaused(_:)`](pictureinpicturecontrollerisplaybackpaused(__)~1a79a1.md) — Asks delegate to indicate whether the playback UI reflects a playing or paused state, regardless of the current playback rate.
- [`pictureInPictureController(_:didTransitionToRenderSize:)`](pictureinpicturecontroller(__didtransitiontorendersize_)~dd7038.md) — Tells the delegate when the system Picture in Picture window changes size.
- [`pictureInPictureController(_:skipByInterval:completion:)`](pictureinpicturecontroller(__skipbyinterval_completion_)~a81769.md) — Tells the delegate that the user has requested skipping forward or backward by the indicated time interval.
