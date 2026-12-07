---
title: "playerView(_:restoreUserInterfaceForPictureInPictureStopWithCompletionHandler:)"
path: /documentation/avkit/avplayerviewpictureinpicturedelegate/playerview(_:restoreuserinterfaceforpictureinpicturestopwithcompletionhandler:)
url: https://developer.apple.com/documentation/avkit/avplayerviewpictureinpicturedelegate/playerview(_:restoreuserinterfaceforpictureinpicturestopwithcompletionhandler:)
kind: method
module: AVKit
platforms: "macOS 10.15+"
---

# playerView(_:restoreUserInterfaceForPictureInPictureStopWithCompletionHandler:)

*Instance Method*

Tells the delegate to restore the user interface before Picture in Picture playback stops.

**Availability:** macOS 10.15+

```swift
optional func playerView(_ playerView: AVPlayerView, restoreUserInterfaceForPictureInPictureStopWithCompletionHandler completionHandler: @escaping @Sendable (Bool) -> Void)
```
*Platforms: macOS*

```swift
optional func playerViewRestoreUserInterfaceForPictureInPictureStop(_ playerView: AVPlayerView) async -> Bool
```
*Platforms: macOS*

## Parameters

- `playerView`: The player view.
- `completionHandler`: The completion handler to call after you’ve restored the user interface.

## See Also

### Responding to Picture in Picture playback events

- [`playerViewWillStartPicture(inPicture:)`](playerviewwillstartpicture(inpicture_)~d216d7.md) — Tells the delegate that Picture in Picture playback is about to start.
- [`playerViewDidStartPicture(inPicture:)`](playerviewdidstartpicture(inpicture_)~b60654.md) — Tells the delegate that Picture in Picture playback started.
- [`playerViewWillStopPicture(inPicture:)`](playerviewwillstoppicture(inpicture_)~75042d.md) — Tells the delegate that Picture in Picture playback is about to stop.
- [`playerViewDidStopPicture(inPicture:)`](playerviewdidstoppicture(inpicture_)~a89163.md) — Tells the delegate that Picture in Picture playback stopped.
- [`playerView(_:failedToStartPictureInPictureWithError:)`](playerview(__failedtostartpictureinpicturewitherror_)~d727de.md) — Tells the delegate that Picture in Picture playback failed to start.
- [`playerViewShouldAutomaticallyDismissAtPicture(inPictureStart:)`](playerviewshouldautomaticallydismissatpicture(inpicturestart_)~b31fe6.md) — Asks the delegate if the player view should miniaturize when Picture in Picture starts.
