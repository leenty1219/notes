---
title: "pictureInPictureControllerTimeRangeForPlayback(_:)"
path: /documentation/avkit/avpictureinpicturesamplebufferplaybackdelegate/pictureinpicturecontrollertimerangeforplayback(_:)
url: https://developer.apple.com/documentation/avkit/avpictureinpicturesamplebufferplaybackdelegate/pictureinpicturecontrollertimerangeforplayback(_:)
kind: method
module: AVKit
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+"
---

# pictureInPictureControllerTimeRangeForPlayback(_:)

*Instance Method*

Asks the delegate for the current playable time range.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+

```swift
func pictureInPictureControllerTimeRangeForPlayback(_ pictureInPictureController: AVPictureInPictureController) -> CMTimeRange
```

## Parameters

- `pictureInPictureController`: The Picture in Picture controller.

## Return Value

A [`CMTimeRange`](../../coremedia/cmtimerange.md) value that defines the content’s time range.

## Discussion

Use the following guidelines when specifying a time range value:

- For live content, return a time range with a duration of [`positiveInfinity`](../../coremedia/cmtime/positiveinfinity.md).
- For nonlive content, return a time range that contains the current time of the sample buffer display layer’s timebase.
- When there’s no content to play, return [`invalid`](../../coremedia/cmtimerange/invalid.md).

The system calls this method whenever you call the [`invalidatePlaybackState()`](../avpictureinpicturecontroller/invalidateplaybackstate().md) method, and at other times as it requires.

## See Also

### Responding to playback events

- [`pictureInPictureController(_:setPlaying:)`](pictureinpicturecontroller(__setplaying_)~fad572.md) — Tells the delegate that the user requested to begin or pause playback.
- [`pictureInPictureControllerIsPlaybackPaused(_:)`](pictureinpicturecontrollerisplaybackpaused(__)~1a79a1.md) — Asks delegate to indicate whether the playback UI reflects a playing or paused state, regardless of the current playback rate.
- [`pictureInPictureController(_:didTransitionToRenderSize:)`](pictureinpicturecontroller(__didtransitiontorendersize_)~dd7038.md) — Tells the delegate when the system Picture in Picture window changes size.
- [`pictureInPictureController(_:skipByInterval:completion:)`](pictureinpicturecontroller(__skipbyinterval_completion_)~a81769.md) — Tells the delegate that the user has requested skipping forward or backward by the indicated time interval.
- [`pictureInPictureControllerShouldProhibitBackgroundAudioPlayback(_:)`](pictureinpicturecontrollershouldprohibitbackgroundaudioplayback(__)~1c2bbf.md) — Asks the delegate whether to always prohibit background audio playback.
