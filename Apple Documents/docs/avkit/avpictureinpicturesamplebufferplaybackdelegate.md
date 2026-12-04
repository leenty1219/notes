---
title: "AVPictureInPictureSampleBufferPlaybackDelegate"
path: /documentation/avkit/avpictureinpicturesamplebufferplaybackdelegate
url: https://developer.apple.com/documentation/avkit/avpictureinpicturesamplebufferplaybackdelegate
kind: protocol
module: AVKit
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+"
---

# AVPictureInPictureSampleBufferPlaybackDelegate

*Protocol*

A protocol for controlling playback from a sample buffer display layer in Picture in Picture.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+

```swift
protocol AVPictureInPictureSampleBufferPlaybackDelegate : NSObjectProtocol
```

## Topics

### Responding to playback events

- [`pictureInPictureController(_:setPlaying:)`](avpictureinpicturesamplebufferplaybackdelegate/pictureinpicturecontroller(__setplaying_)~fad572.md) — Tells the delegate that the user requested to begin or pause playback.
- [`pictureInPictureControllerTimeRangeForPlayback(_:)`](avpictureinpicturesamplebufferplaybackdelegate/pictureinpicturecontrollertimerangeforplayback(__)~b12368.md) — Asks the delegate for the current playable time range.
- [`pictureInPictureControllerIsPlaybackPaused(_:)`](avpictureinpicturesamplebufferplaybackdelegate/pictureinpicturecontrollerisplaybackpaused(__)~1a79a1.md) — Asks delegate to indicate whether the playback UI reflects a playing or paused state, regardless of the current playback rate.
- [`pictureInPictureController(_:didTransitionToRenderSize:)`](avpictureinpicturesamplebufferplaybackdelegate/pictureinpicturecontroller(__didtransitiontorendersize_)~dd7038.md) — Tells the delegate when the system Picture in Picture window changes size.
- [`pictureInPictureController(_:skipByInterval:completion:)`](avpictureinpicturesamplebufferplaybackdelegate/pictureinpicturecontroller(__skipbyinterval_completion_)~a81769.md) — Tells the delegate that the user has requested skipping forward or backward by the indicated time interval.
- [`pictureInPictureControllerShouldProhibitBackgroundAudioPlayback(_:)`](avpictureinpicturesamplebufferplaybackdelegate/pictureinpicturecontrollershouldprohibitbackgroundaudioplayback(__)~1c2bbf.md) — Asks the delegate whether to always prohibit background audio playback.

## Relationships

### Inherits From

- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Picture in Picture

- [Adopting Picture in Picture in a standard player](adopting-picture-in-picture-in-a-standard-player.md) — Add Picture in Picture (PiP) playback to your app using a player view controller.
- [Adopting Picture in Picture in a custom player](adopting-picture-in-picture-in-a-custom-player.md) — Add controls to your custom player user interface to invoke Picture in Picture (PiP) playback.
- [Adopting Picture in Picture for video calls](adopting-picture-in-picture-for-video-calls.md) — Add multitasking capability to your video-call apps by using Picture in Picture (PiP).
- [Adopting Picture in Picture playback in tvOS](adopting-picture-in-picture-playback-in-tvos.md) — Add advanced multitasking capabilities to your video apps by using Picture in Picture playback in tvOS.
- [`AVPictureInPictureController`](avpictureinpicturecontroller.md) — A controller that responds to user-initiated Picture in Picture playback of video in a floating, resizable window.
- [`AVPictureInPictureControllerDelegate`](avpictureinpicturecontrollerdelegate.md) — A protocol to adopt to respond to Picture in Picture events.
- [`AVPictureInPictureVideoCallViewController`](avpictureinpicturevideocallviewcontroller.md) — A view controller that presents content from a video call in Picture in Picture.
- [`AVPlayerViewPictureInPictureDelegate`](avplayerviewpictureinpicturedelegate.md) — A protocol that defines the methods to implement to respond to Picture in Picture playback events.
