---
title: "playerViewControllerShouldAutomaticallyDismissAtPictureInPictureStart(_:)"
path: /documentation/avkit/avplayerviewcontrollerdelegate/playerviewcontrollershouldautomaticallydismissatpictureinpicturestart(_:)
url: https://developer.apple.com/documentation/avkit/avplayerviewcontrollerdelegate/playerviewcontrollershouldautomaticallydismissatpictureinpicturestart(_:)
kind: method
module: AVKit
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, tvOS 14.0+, visionOS 1.0+"
---

# playerViewControllerShouldAutomaticallyDismissAtPictureInPictureStart(_:)

*Instance Method*

Asks the delegate whether the player view controller automatically dismisses itself when Picture in Picture starts.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, tvOS 14.0+, visionOS 1.0+

```swift
optional func playerViewControllerShouldAutomaticallyDismissAtPictureInPictureStart(_ playerViewController: AVPlayerViewController) -> Bool
```

## Parameters

- `playerViewController`: The player view controller.

## Return Value

`true` to indicate that the player view controller automatically dismisses itself; otherwise `false`.

## Discussion

Implement this method and return `false` to prevent the player view controller from automatically dismissing when Picture in Picture starts.

## See Also

### Responding to Picture in Picture life cycle events

- [`playerViewControllerWillStartPictureInPicture(_:)`](playerviewcontrollerwillstartpictureinpicture(__)~4a5b63.md) — Tells the delegate when Picture in Picture is about to start.
- [`playerViewControllerDidStartPictureInPicture(_:)`](playerviewcontrollerdidstartpictureinpicture(__)~5bd8ee.md) — Tells the delegate when Picture in Picture starts.
- [`playerViewController(_:failedToStartPictureInPictureWithError:)`](playerviewcontroller(__failedtostartpictureinpicturewitherror_)~fa0b53.md) — Tells the delegate when Picture in Picture fails to start.
- [`playerViewControllerWillStopPictureInPicture(_:)`](playerviewcontrollerwillstoppictureinpicture(__)~a2997e.md) — Tells the delegate when Picture in Picture is about to stop.
- [`playerViewControllerDidStopPictureInPicture(_:)`](playerviewcontrollerdidstoppictureinpicture(__)~ec6740.md) — Tells the delegate when Picture in Picture stops.
- [`playerViewController(_:restoreUserInterfaceForPictureInPictureStopWithCompletionHandler:)`](playerviewcontroller(__restoreuserinterfaceforpictureinpicturestopwithcompletionhandler_)~7fa26f.md) — Tells the delegate when Picture in Picture is about to stop so you can restore your app’s user interface.
