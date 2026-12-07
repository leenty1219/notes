---
title: "AVPlayerViewPictureInPictureDelegate"
path: /documentation/avkit/avplayerviewpictureinpicturedelegate
url: https://developer.apple.com/documentation/avkit/avplayerviewpictureinpicturedelegate
kind: protocol
module: AVKit
platforms: "macOS 10.15+"
---

# AVPlayerViewPictureInPictureDelegate

*Protocol*

A protocol that defines the methods to implement to respond to Picture in Picture playback events.

**Availability:** macOS 10.15+

```swift
protocol AVPlayerViewPictureInPictureDelegate : NSObjectProtocol
```

## Topics

### Responding to Picture in Picture playback events

- [`playerViewWillStartPicture(inPicture:)`](avplayerviewpictureinpicturedelegate/playerviewwillstartpicture(inpicture_)~d216d7.md) — Tells the delegate that Picture in Picture playback is about to start.
- [`playerViewDidStartPicture(inPicture:)`](avplayerviewpictureinpicturedelegate/playerviewdidstartpicture(inpicture_)~b60654.md) — Tells the delegate that Picture in Picture playback started.
- [`playerViewWillStopPicture(inPicture:)`](avplayerviewpictureinpicturedelegate/playerviewwillstoppicture(inpicture_)~75042d.md) — Tells the delegate that Picture in Picture playback is about to stop.
- [`playerViewDidStopPicture(inPicture:)`](avplayerviewpictureinpicturedelegate/playerviewdidstoppicture(inpicture_)~a89163.md) — Tells the delegate that Picture in Picture playback stopped.
- [`playerView(_:failedToStartPictureInPictureWithError:)`](avplayerviewpictureinpicturedelegate/playerview(__failedtostartpictureinpicturewitherror_)~d727de.md) — Tells the delegate that Picture in Picture playback failed to start.
- [`playerView(_:restoreUserInterfaceForPictureInPictureStopWithCompletionHandler:)`](avplayerviewpictureinpicturedelegate/playerview(__restoreuserinterfaceforpictureinpicturestopwithcompletionhandler_)~c03019.md) — Tells the delegate to restore the user interface before Picture in Picture playback stops.
- [`playerViewShouldAutomaticallyDismissAtPicture(inPictureStart:)`](avplayerviewpictureinpicturedelegate/playerviewshouldautomaticallydismissatpicture(inpicturestart_)~b31fe6.md) — Asks the delegate if the player view should miniaturize when Picture in Picture starts.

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
- [`AVPictureInPictureSampleBufferPlaybackDelegate`](avpictureinpicturesamplebufferplaybackdelegate.md) — A protocol for controlling playback from a sample buffer display layer in Picture in Picture.
- [`AVPictureInPictureVideoCallViewController`](avpictureinpicturevideocallviewcontroller.md) — A view controller that presents content from a video call in Picture in Picture.
