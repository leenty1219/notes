---
title: "pictureInPictureControllerIsPlaybackPaused(_:)"
path: /documentation/avkit/avpictureinpicturesamplebufferplaybackdelegate/pictureinpicturecontrollerisplaybackpaused(_:)
url: https://developer.apple.com/documentation/avkit/avpictureinpicturesamplebufferplaybackdelegate/pictureinpicturecontrollerisplaybackpaused(_:)
kind: method
module: AVKit
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+"
---

# pictureInPictureControllerIsPlaybackPaused(_:)

*Instance Method*

Asks delegate to indicate whether the playback UI reflects a playing or paused state, regardless of the current playback rate.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+

```swift
func pictureInPictureControllerIsPlaybackPaused(_ pictureInPictureController: AVPictureInPictureController) -> Bool
```

## Parameters

- `pictureInPictureController`: The Picture in Picture controller.

## Return Value

`true` to indicate a paused state, otherwise `false`.

## Discussion

The system calls this method whenever you call its [`invalidatePlaybackState()`](../avpictureinpicturecontroller/invalidateplaybackstate().md) method, and at other times as it requires.

## See Also

### Responding to playback events

- [`pictureInPictureController(_:setPlaying:)`](pictureinpicturecontroller(__setplaying_)~fad572.md) — Tells the delegate that the user requested to begin or pause playback.
- [`pictureInPictureControllerTimeRangeForPlayback(_:)`](pictureinpicturecontrollertimerangeforplayback(__)~b12368.md) — Asks the delegate for the current playable time range.
- [`pictureInPictureController(_:didTransitionToRenderSize:)`](pictureinpicturecontroller(__didtransitiontorendersize_)~dd7038.md) — Tells the delegate when the system Picture in Picture window changes size.
- [`pictureInPictureController(_:skipByInterval:completion:)`](pictureinpicturecontroller(__skipbyinterval_completion_)~a81769.md) — Tells the delegate that the user has requested skipping forward or backward by the indicated time interval.
- [`pictureInPictureControllerShouldProhibitBackgroundAudioPlayback(_:)`](pictureinpicturecontrollershouldprohibitbackgroundaudioplayback(__)~1c2bbf.md) — Asks the delegate whether to always prohibit background audio playback.
