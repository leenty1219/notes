---
title: "playerViewController(_:failedToStartPictureInPictureWithError:)"
path: /documentation/avkit/avplayerviewcontrollerdelegate/playerviewcontroller(_:failedtostartpictureinpicturewitherror:)
url: https://developer.apple.com/documentation/avkit/avplayerviewcontrollerdelegate/playerviewcontroller(_:failedtostartpictureinpicturewitherror:)
kind: method
module: AVKit
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, tvOS 14.0+, visionOS 1.0+"
---

# playerViewController(_:failedToStartPictureInPictureWithError:)

*Instance Method*

Tells the delegate when Picture in Picture fails to start.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, tvOS 14.0+, visionOS 1.0+

```swift
optional func playerViewController(_ playerViewController: AVPlayerViewController, failedToStartPictureInPictureWithError error: any Error)
```

## Parameters

- `playerViewController`: The player view controller.
- `error`: An error object that describes the failure.

## See Also

### Responding to Picture in Picture life cycle events

- [`playerViewControllerShouldAutomaticallyDismissAtPictureInPictureStart(_:)`](playerviewcontrollershouldautomaticallydismissatpictureinpicturestart(__)~2d561d.md) — Asks the delegate whether the player view controller automatically dismisses itself when Picture in Picture starts.
- [`playerViewControllerWillStartPictureInPicture(_:)`](playerviewcontrollerwillstartpictureinpicture(__)~4a5b63.md) — Tells the delegate when Picture in Picture is about to start.
- [`playerViewControllerDidStartPictureInPicture(_:)`](playerviewcontrollerdidstartpictureinpicture(__)~5bd8ee.md) — Tells the delegate when Picture in Picture starts.
- [`playerViewControllerWillStopPictureInPicture(_:)`](playerviewcontrollerwillstoppictureinpicture(__)~a2997e.md) — Tells the delegate when Picture in Picture is about to stop.
- [`playerViewControllerDidStopPictureInPicture(_:)`](playerviewcontrollerdidstoppictureinpicture(__)~ec6740.md) — Tells the delegate when Picture in Picture stops.
- [`playerViewController(_:restoreUserInterfaceForPictureInPictureStopWithCompletionHandler:)`](playerviewcontroller(__restoreuserinterfaceforpictureinpicturestopwithcompletionhandler_)~7fa26f.md) — Tells the delegate when Picture in Picture is about to stop so you can restore your app’s user interface.
