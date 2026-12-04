---
title: "playerView(_:failedToStartPictureInPictureWithError:)"
path: /documentation/avkit/avplayerviewpictureinpicturedelegate/playerview(_:failedtostartpictureinpicturewitherror:)
url: https://developer.apple.com/documentation/avkit/avplayerviewpictureinpicturedelegate/playerview(_:failedtostartpictureinpicturewitherror:)
kind: method
module: AVKit
platforms: "macOS 10.15+"
---

# playerView(_:failedToStartPictureInPictureWithError:)

*Instance Method*

Tells the delegate that Picture in Picture playback failed to start.

**Availability:** macOS 10.15+

```swift
optional func playerView(_ playerView: AVPlayerView, failedToStartPictureInPictureWithError error: any Error)
```

## Parameters

- `playerView`: The player view.
- `error`: An error object describing the failure.

## See Also

### Responding to Picture in Picture playback events

- [`playerViewWillStartPicture(inPicture:)`](playerviewwillstartpicture(inpicture_)~d216d7.md) — Tells the delegate that Picture in Picture playback is about to start.
- [`playerViewDidStartPicture(inPicture:)`](playerviewdidstartpicture(inpicture_)~b60654.md) — Tells the delegate that Picture in Picture playback started.
- [`playerViewWillStopPicture(inPicture:)`](playerviewwillstoppicture(inpicture_)~75042d.md) — Tells the delegate that Picture in Picture playback is about to stop.
- [`playerViewDidStopPicture(inPicture:)`](playerviewdidstoppicture(inpicture_)~a89163.md) — Tells the delegate that Picture in Picture playback stopped.
- [`playerView(_:restoreUserInterfaceForPictureInPictureStopWithCompletionHandler:)`](playerview(__restoreuserinterfaceforpictureinpicturestopwithcompletionhandler_)~c03019.md) — Tells the delegate to restore the user interface before Picture in Picture playback stops.
- [`playerViewShouldAutomaticallyDismissAtPicture(inPictureStart:)`](playerviewshouldautomaticallydismissatpicture(inpicturestart_)~b31fe6.md) — Asks the delegate if the player view should miniaturize when Picture in Picture starts.
