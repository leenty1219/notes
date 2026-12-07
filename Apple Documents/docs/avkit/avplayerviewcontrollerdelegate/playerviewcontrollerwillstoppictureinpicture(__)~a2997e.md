---
title: "playerViewControllerWillStopPictureInPicture(_:)"
path: /documentation/avkit/avplayerviewcontrollerdelegate/playerviewcontrollerwillstoppictureinpicture(_:)
url: https://developer.apple.com/documentation/avkit/avplayerviewcontrollerdelegate/playerviewcontrollerwillstoppictureinpicture(_:)
kind: method
module: AVKit
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, tvOS 14.0+, visionOS 1.0+"
---

# playerViewControllerWillStopPictureInPicture(_:)

*Instance Method*

Tells the delegate when Picture in Picture is about to stop.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, tvOS 14.0+, visionOS 1.0+

```swift
optional func playerViewControllerWillStopPictureInPicture(_ playerViewController: AVPlayerViewController)
```

## Parameters

- `playerViewController`: The player view controller to which you’ve assigned the delegate.

## Mentioned in

- [Adopting Picture in Picture in a standard player](../adopting-picture-in-picture-in-a-standard-player.md)

## Discussion

Implement this method to update the state of your user interface, like presenting or enabling playback controls.

## See Also

### Responding to Picture in Picture life cycle events

- [`playerViewControllerShouldAutomaticallyDismissAtPictureInPictureStart(_:)`](playerviewcontrollershouldautomaticallydismissatpictureinpicturestart(__)~2d561d.md) — Asks the delegate whether the player view controller automatically dismisses itself when Picture in Picture starts.
- [`playerViewControllerWillStartPictureInPicture(_:)`](playerviewcontrollerwillstartpictureinpicture(__)~4a5b63.md) — Tells the delegate when Picture in Picture is about to start.
- [`playerViewControllerDidStartPictureInPicture(_:)`](playerviewcontrollerdidstartpictureinpicture(__)~5bd8ee.md) — Tells the delegate when Picture in Picture starts.
- [`playerViewController(_:failedToStartPictureInPictureWithError:)`](playerviewcontroller(__failedtostartpictureinpicturewitherror_)~fa0b53.md) — Tells the delegate when Picture in Picture fails to start.
- [`playerViewControllerDidStopPictureInPicture(_:)`](playerviewcontrollerdidstoppictureinpicture(__)~ec6740.md) — Tells the delegate when Picture in Picture stops.
- [`playerViewController(_:restoreUserInterfaceForPictureInPictureStopWithCompletionHandler:)`](playerviewcontroller(__restoreuserinterfaceforpictureinpicturestopwithcompletionhandler_)~7fa26f.md) — Tells the delegate when Picture in Picture is about to stop so you can restore your app’s user interface.
