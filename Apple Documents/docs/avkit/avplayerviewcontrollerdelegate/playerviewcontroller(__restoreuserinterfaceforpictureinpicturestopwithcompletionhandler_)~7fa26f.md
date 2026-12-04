---
title: "playerViewController(_:restoreUserInterfaceForPictureInPictureStopWithCompletionHandler:)"
path: /documentation/avkit/avplayerviewcontrollerdelegate/playerviewcontroller(_:restoreuserinterfaceforpictureinpicturestopwithcompletionhandler:)
url: https://developer.apple.com/documentation/avkit/avplayerviewcontrollerdelegate/playerviewcontroller(_:restoreuserinterfaceforpictureinpicturestopwithcompletionhandler:)
kind: method
module: AVKit
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, tvOS 14.0+, visionOS 1.0+"
---

# playerViewController(_:restoreUserInterfaceForPictureInPictureStopWithCompletionHandler:)

*Instance Method*

Tells the delegate when Picture in Picture is about to stop so you can restore your app’s user interface.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, tvOS 14.0+, visionOS 1.0+

```swift
optional func playerViewController(_ playerViewController: AVPlayerViewController, restoreUserInterfaceForPictureInPictureStopWithCompletionHandler completionHandler: @escaping @Sendable (Bool) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst, tvOS, visionOS*

```swift
optional func playerViewControllerRestoreUserInterfaceForPictureInPictureStop(_ playerViewController: AVPlayerViewController) async -> Bool
```
*Platforms: iOS, iPadOS, Mac Catalyst, tvOS, visionOS*

## Parameters

- `playerViewController`: The player view controller.
- `completionHandler`: You must call the completion handler with a value of `true` to allow the system to finish restoring your app’s user interface.

## Mentioned in

- [Adopting Picture in Picture in a standard player](../adopting-picture-in-picture-in-a-standard-player.md)

## Discussion

Implement this method to reestablish your playback user interface when PiP ends. The framework calls this method no matter how PiP ends, whether it’s because the user ended playback, the user tapped the button to return ongoing video playback to your app, or the video finished playing on its own.

## See Also

### Responding to Picture in Picture life cycle events

- [`playerViewControllerShouldAutomaticallyDismissAtPictureInPictureStart(_:)`](playerviewcontrollershouldautomaticallydismissatpictureinpicturestart(__)~2d561d.md) — Asks the delegate whether the player view controller automatically dismisses itself when Picture in Picture starts.
- [`playerViewControllerWillStartPictureInPicture(_:)`](playerviewcontrollerwillstartpictureinpicture(__)~4a5b63.md) — Tells the delegate when Picture in Picture is about to start.
- [`playerViewControllerDidStartPictureInPicture(_:)`](playerviewcontrollerdidstartpictureinpicture(__)~5bd8ee.md) — Tells the delegate when Picture in Picture starts.
- [`playerViewController(_:failedToStartPictureInPictureWithError:)`](playerviewcontroller(__failedtostartpictureinpicturewitherror_)~fa0b53.md) — Tells the delegate when Picture in Picture fails to start.
- [`playerViewControllerWillStopPictureInPicture(_:)`](playerviewcontrollerwillstoppictureinpicture(__)~a2997e.md) — Tells the delegate when Picture in Picture is about to stop.
- [`playerViewControllerDidStopPictureInPicture(_:)`](playerviewcontrollerdidstoppictureinpicture(__)~ec6740.md) — Tells the delegate when Picture in Picture stops.
