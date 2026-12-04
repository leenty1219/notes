---
title: "playerViewControllerDidStopPictureInPicture(_:)"
path: /documentation/avkit/avplayerviewcontrollerdelegate/playerviewcontrollerdidstoppictureinpicture(_:)
url: https://developer.apple.com/documentation/avkit/avplayerviewcontrollerdelegate/playerviewcontrollerdidstoppictureinpicture(_:)
kind: method
module: AVKit
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, tvOS 14.0+, visionOS 1.0+"
---

# playerViewControllerDidStopPictureInPicture(_:)

*Instance Method*

Tells the delegate when Picture in Picture stops.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, tvOS 14.0+, visionOS 1.0+

```swift
optional func playerViewControllerDidStopPictureInPicture(_ playerViewController: AVPlayerViewController)
```

## Parameters

- `playerViewController`: The player view controller.

## Mentioned in

- [Adopting Picture in Picture in a standard player](../adopting-picture-in-picture-in-a-standard-player.md)

## Discussion

Don’t restore your app’s user interface in your implementation of this method. Instead, do it in the [`playerViewController(_:restoreUserInterfaceForPictureInPictureStopWithCompletionHandler:)`](playerviewcontroller(__restoreuserinterfaceforpictureinpicturestopwithcompletionhandler_)~7fa26f.md) method.

## See Also

### Responding to Picture in Picture life cycle events

- [`playerViewControllerShouldAutomaticallyDismissAtPictureInPictureStart(_:)`](playerviewcontrollershouldautomaticallydismissatpictureinpicturestart(__)~2d561d.md) — Asks the delegate whether the player view controller automatically dismisses itself when Picture in Picture starts.
- [`playerViewControllerWillStartPictureInPicture(_:)`](playerviewcontrollerwillstartpictureinpicture(__)~4a5b63.md) — Tells the delegate when Picture in Picture is about to start.
- [`playerViewControllerDidStartPictureInPicture(_:)`](playerviewcontrollerdidstartpictureinpicture(__)~5bd8ee.md) — Tells the delegate when Picture in Picture starts.
- [`playerViewController(_:failedToStartPictureInPictureWithError:)`](playerviewcontroller(__failedtostartpictureinpicturewitherror_)~fa0b53.md) — Tells the delegate when Picture in Picture fails to start.
- [`playerViewControllerWillStopPictureInPicture(_:)`](playerviewcontrollerwillstoppictureinpicture(__)~a2997e.md) — Tells the delegate when Picture in Picture is about to stop.
- [`playerViewController(_:restoreUserInterfaceForPictureInPictureStopWithCompletionHandler:)`](playerviewcontroller(__restoreuserinterfaceforpictureinpicturestopwithcompletionhandler_)~7fa26f.md) — Tells the delegate when Picture in Picture is about to stop so you can restore your app’s user interface.
