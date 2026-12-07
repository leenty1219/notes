---
title: "pictureInPictureController(_:didTransitionToRenderSize:)"
path: /documentation/avkit/avpictureinpicturesamplebufferplaybackdelegate/pictureinpicturecontroller(_:didtransitiontorendersize:)
url: https://developer.apple.com/documentation/avkit/avpictureinpicturesamplebufferplaybackdelegate/pictureinpicturecontroller(_:didtransitiontorendersize:)
kind: method
module: AVKit
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+"
---

# pictureInPictureController(_:didTransitionToRenderSize:)

*Instance Method*

Tells the delegate when the system Picture in Picture window changes size.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+

```swift
func pictureInPictureController(_ pictureInPictureController: AVPictureInPictureController, didTransitionToRenderSize newRenderSize: CMVideoDimensions)
```

## Parameters

- `pictureInPictureController`: The Picture in Picture controller.
- `newRenderSize`: The Picture in Picture content’s rendered size, in pixels.

## Discussion

Take the new render size and the [`isPictureInPictureActive`](../avpictureinpicturecontroller/ispictureinpictureactive.md) state into account when choosing media variants to avoid uncessary decoding overhead.

## See Also

### Responding to playback events

- [`pictureInPictureController(_:setPlaying:)`](pictureinpicturecontroller(__setplaying_)~fad572.md) — Tells the delegate that the user requested to begin or pause playback.
- [`pictureInPictureControllerTimeRangeForPlayback(_:)`](pictureinpicturecontrollertimerangeforplayback(__)~b12368.md) — Asks the delegate for the current playable time range.
- [`pictureInPictureControllerIsPlaybackPaused(_:)`](pictureinpicturecontrollerisplaybackpaused(__)~1a79a1.md) — Asks delegate to indicate whether the playback UI reflects a playing or paused state, regardless of the current playback rate.
- [`pictureInPictureController(_:skipByInterval:completion:)`](pictureinpicturecontroller(__skipbyinterval_completion_)~a81769.md) — Tells the delegate that the user has requested skipping forward or backward by the indicated time interval.
- [`pictureInPictureControllerShouldProhibitBackgroundAudioPlayback(_:)`](pictureinpicturecontrollershouldprohibitbackgroundaudioplayback(__)~1c2bbf.md) — Asks the delegate whether to always prohibit background audio playback.
