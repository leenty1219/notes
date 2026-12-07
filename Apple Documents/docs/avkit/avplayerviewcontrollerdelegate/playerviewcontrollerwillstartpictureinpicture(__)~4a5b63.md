---
title: "playerViewControllerWillStartPictureInPicture(_:)"
path: /documentation/avkit/avplayerviewcontrollerdelegate/playerviewcontrollerwillstartpictureinpicture(_:)
url: https://developer.apple.com/documentation/avkit/avplayerviewcontrollerdelegate/playerviewcontrollerwillstartpictureinpicture(_:)
kind: method
module: AVKit
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, tvOS 14.0+, visionOS 1.0+"
---

# playerViewControllerWillStartPictureInPicture(_:)

*Instance Method*

Tells the delegate when Picture in Picture is about to start.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, tvOS 14.0+, visionOS 1.0+

```swift
optional func playerViewControllerWillStartPictureInPicture(_ playerViewController: AVPlayerViewController)
```

## Parameters

- `playerViewController`: The player view controller.

## Mentioned in

- [Adopting Picture in Picture in a standard player](../adopting-picture-in-picture-in-a-standard-player.md)

## Discussion

Implement this method to update your player user interface, such as hiding or disabling playback controls, prior to PiP starting.

## See Also

### Responding to Picture in Picture life cycle events

- [`playerViewControllerShouldAutomaticallyDismissAtPictureInPictureStart(_:)`](playerviewcontrollershouldautomaticallydismissatpictureinpicturestart(__)~2d561d.md) — Asks the delegate whether the player view controller automatically dismisses itself when Picture in Picture starts.
- [`playerViewControllerDidStartPictureInPicture(_:)`](playerviewcontrollerdidstartpictureinpicture(__)~5bd8ee.md) — Tells the delegate when Picture in Picture starts.
- [`playerViewController(_:failedToStartPictureInPictureWithError:)`](playerviewcontroller(__failedtostartpictureinpicturewitherror_)~fa0b53.md) — Tells the delegate when Picture in Picture fails to start.
- [`playerViewControllerWillStopPictureInPicture(_:)`](playerviewcontrollerwillstoppictureinpicture(__)~a2997e.md) — Tells the delegate when Picture in Picture is about to stop.
- [`playerViewControllerDidStopPictureInPicture(_:)`](playerviewcontrollerdidstoppictureinpicture(__)~ec6740.md) — Tells the delegate when Picture in Picture stops.
- [`playerViewController(_:restoreUserInterfaceForPictureInPictureStopWithCompletionHandler:)`](playerviewcontroller(__restoreuserinterfaceforpictureinpicturestopwithcompletionhandler_)~7fa26f.md) — Tells the delegate when Picture in Picture is about to stop so you can restore your app’s user interface.
