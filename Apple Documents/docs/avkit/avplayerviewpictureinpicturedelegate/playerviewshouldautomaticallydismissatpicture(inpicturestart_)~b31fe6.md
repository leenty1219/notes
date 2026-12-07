---
title: "playerViewShouldAutomaticallyDismissAtPicture(inPictureStart:)"
path: /documentation/avkit/avplayerviewpictureinpicturedelegate/playerviewshouldautomaticallydismissatpicture(inpicturestart:)
url: https://developer.apple.com/documentation/avkit/avplayerviewpictureinpicturedelegate/playerviewshouldautomaticallydismissatpicture(inpicturestart:)
kind: method
module: AVKit
platforms: "macOS 10.15+"
---

# playerViewShouldAutomaticallyDismissAtPicture(inPictureStart:)

*Instance Method*

Asks the delegate if the player view should miniaturize when Picture in Picture starts.

**Availability:** macOS 10.15+

```swift
optional func playerViewShouldAutomaticallyDismissAtPicture(inPictureStart playerView: AVPlayerView) -> Bool
```

## Parameters

- `playerView`: The player view.

## Return Value

`true` if the player view should automatically be miniaturized; otherwise `false`.

## See Also

### Responding to Picture in Picture playback events

- [`playerViewWillStartPicture(inPicture:)`](playerviewwillstartpicture(inpicture_)~d216d7.md) — Tells the delegate that Picture in Picture playback is about to start.
- [`playerViewDidStartPicture(inPicture:)`](playerviewdidstartpicture(inpicture_)~b60654.md) — Tells the delegate that Picture in Picture playback started.
- [`playerViewWillStopPicture(inPicture:)`](playerviewwillstoppicture(inpicture_)~75042d.md) — Tells the delegate that Picture in Picture playback is about to stop.
- [`playerViewDidStopPicture(inPicture:)`](playerviewdidstoppicture(inpicture_)~a89163.md) — Tells the delegate that Picture in Picture playback stopped.
- [`playerView(_:failedToStartPictureInPictureWithError:)`](playerview(__failedtostartpictureinpicturewitherror_)~d727de.md) — Tells the delegate that Picture in Picture playback failed to start.
- [`playerView(_:restoreUserInterfaceForPictureInPictureStopWithCompletionHandler:)`](playerview(__restoreuserinterfaceforpictureinpicturestopwithcompletionhandler_)~c03019.md) — Tells the delegate to restore the user interface before Picture in Picture playback stops.
