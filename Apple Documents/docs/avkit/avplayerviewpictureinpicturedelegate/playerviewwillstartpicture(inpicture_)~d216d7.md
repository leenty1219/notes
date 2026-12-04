---
title: "playerViewWillStartPicture(inPicture:)"
path: /documentation/avkit/avplayerviewpictureinpicturedelegate/playerviewwillstartpicture(inpicture:)
url: https://developer.apple.com/documentation/avkit/avplayerviewpictureinpicturedelegate/playerviewwillstartpicture(inpicture:)
kind: method
module: AVKit
platforms: "macOS 10.15+"
---

# playerViewWillStartPicture(inPicture:)

*Instance Method*

Tells the delegate that Picture in Picture playback is about to start.

**Availability:** macOS 10.15+

```swift
optional func playerViewWillStartPicture(inPicture playerView: AVPlayerView)
```

## Parameters

- `playerView`: The player view.

## See Also

### Responding to Picture in Picture playback events

- [`playerViewDidStartPicture(inPicture:)`](playerviewdidstartpicture(inpicture_)~b60654.md) — Tells the delegate that Picture in Picture playback started.
- [`playerViewWillStopPicture(inPicture:)`](playerviewwillstoppicture(inpicture_)~75042d.md) — Tells the delegate that Picture in Picture playback is about to stop.
- [`playerViewDidStopPicture(inPicture:)`](playerviewdidstoppicture(inpicture_)~a89163.md) — Tells the delegate that Picture in Picture playback stopped.
- [`playerView(_:failedToStartPictureInPictureWithError:)`](playerview(__failedtostartpictureinpicturewitherror_)~d727de.md) — Tells the delegate that Picture in Picture playback failed to start.
- [`playerView(_:restoreUserInterfaceForPictureInPictureStopWithCompletionHandler:)`](playerview(__restoreuserinterfaceforpictureinpicturestopwithcompletionhandler_)~c03019.md) — Tells the delegate to restore the user interface before Picture in Picture playback stops.
- [`playerViewShouldAutomaticallyDismissAtPicture(inPictureStart:)`](playerviewshouldautomaticallydismissatpicture(inpicturestart_)~b31fe6.md) — Asks the delegate if the player view should miniaturize when Picture in Picture starts.
