---
title: "pictureInPictureController(_:setPlaying:)"
path: /documentation/avkit/avpictureinpicturesamplebufferplaybackdelegate/pictureinpicturecontroller(_:setplaying:)
url: https://developer.apple.com/documentation/avkit/avpictureinpicturesamplebufferplaybackdelegate/pictureinpicturecontroller(_:setplaying:)
kind: method
module: AVKit
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+"
---

# pictureInPictureController(_:setPlaying:)

*Instance Method*

Tells the delegate that the user requested to begin or pause playback.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+

```swift
func pictureInPictureController(_ pictureInPictureController: AVPictureInPictureController, setPlaying playing: Bool)
```

## Parameters

- `pictureInPictureController`: The Picture in Picture controller.
- `playing`: A Boolean value that indicates whether to begin or pause playback.

## See Also

### Responding to playback events

- [`pictureInPictureControllerTimeRangeForPlayback(_:)`](pictureinpicturecontrollertimerangeforplayback(__)~b12368.md) — Asks the delegate for the current playable time range.
- [`pictureInPictureControllerIsPlaybackPaused(_:)`](pictureinpicturecontrollerisplaybackpaused(__)~1a79a1.md) — Asks delegate to indicate whether the playback UI reflects a playing or paused state, regardless of the current playback rate.
- [`pictureInPictureController(_:didTransitionToRenderSize:)`](pictureinpicturecontroller(__didtransitiontorendersize_)~dd7038.md) — Tells the delegate when the system Picture in Picture window changes size.
- [`pictureInPictureController(_:skipByInterval:completion:)`](pictureinpicturecontroller(__skipbyinterval_completion_)~a81769.md) — Tells the delegate that the user has requested skipping forward or backward by the indicated time interval.
- [`pictureInPictureControllerShouldProhibitBackgroundAudioPlayback(_:)`](pictureinpicturecontrollershouldprohibitbackgroundaudioplayback(__)~1c2bbf.md) — Asks the delegate whether to always prohibit background audio playback.
