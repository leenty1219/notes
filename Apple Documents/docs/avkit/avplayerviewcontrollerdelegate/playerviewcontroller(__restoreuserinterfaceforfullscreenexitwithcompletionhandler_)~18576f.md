---
title: "playerViewController(_:restoreUserInterfaceForFullScreenExitWithCompletionHandler:)"
path: /documentation/avkit/avplayerviewcontrollerdelegate/playerviewcontroller(_:restoreuserinterfaceforfullscreenexitwithcompletionhandler:)
url: https://developer.apple.com/documentation/avkit/avplayerviewcontrollerdelegate/playerviewcontroller(_:restoreuserinterfaceforfullscreenexitwithcompletionhandler:)
kind: method
module: AVKit
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, visionOS 1.0+"
---

# playerViewController(_:restoreUserInterfaceForFullScreenExitWithCompletionHandler:)

*Instance Method*

Tells the delegate to restore the app’s user interface after returning from a full-screen presentation.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, visionOS 1.0+

```swift
optional func playerViewController(_ playerViewController: AVPlayerViewController, restoreUserInterfaceForFullScreenExitWithCompletionHandler completionHandler: @escaping @Sendable (Bool) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst, visionOS*

```swift
optional func playerViewControllerRestoreUserInterfaceForFullScreenExit(_ playerViewController: AVPlayerViewController) async -> Bool
```
*Platforms: iOS, iPadOS, Mac Catalyst, visionOS*

## Parameters

- `playerViewController`: The player view controller.
- `completionHandler`: The completion handler to call for the system to finish restoring your user interface. You must invoke this callback with a value of `true`.

## See Also

### Responding to full-screen presentations

- [`playerViewController(_:willBeginFullScreenPresentationWithAnimationCoordinator:)`](playerviewcontroller(__willbeginfullscreenpresentationwithanimationcoordinator_)~9bd389.md) — Tells the delegate when the player view controller is about to start full-screen display.
- [`playerViewController(_:willEndFullScreenPresentationWithAnimationCoordinator:)`](playerviewcontroller(__willendfullscreenpresentationwithanimationcoordinator_)~ad0d73.md) — Tells the delegate when the player view controller is about to end full-screen display.
