---
title: "playerViewController(_:willEndFullScreenPresentationWithAnimationCoordinator:)"
path: /documentation/avkit/avplayerviewcontrollerdelegate/playerviewcontroller(_:willendfullscreenpresentationwithanimationcoordinator:)
url: https://developer.apple.com/documentation/avkit/avplayerviewcontrollerdelegate/playerviewcontroller(_:willendfullscreenpresentationwithanimationcoordinator:)
kind: method
module: AVKit
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, visionOS 1.0+"
---

# playerViewController(_:willEndFullScreenPresentationWithAnimationCoordinator:)

*Instance Method*

Tells the delegate when the player view controller is about to end full-screen display.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, visionOS 1.0+

```swift
optional func playerViewController(_ playerViewController: AVPlayerViewController, willEndFullScreenPresentationWithAnimationCoordinator coordinator: any UIViewControllerTransitionCoordinator)
```

## Parameters

- `playerViewController`: The player view controller.
- `coordinator`: The transition coordinator to use when coordinating animations.

## See Also

### Responding to full-screen presentations

- [`playerViewController(_:willBeginFullScreenPresentationWithAnimationCoordinator:)`](playerviewcontroller(__willbeginfullscreenpresentationwithanimationcoordinator_)~9bd389.md) — Tells the delegate when the player view controller is about to start full-screen display.
- [`playerViewController(_:restoreUserInterfaceForFullScreenExitWithCompletionHandler:)`](playerviewcontroller(__restoreuserinterfaceforfullscreenexitwithcompletionhandler_)~18576f.md) — Tells the delegate to restore the app’s user interface after returning from a full-screen presentation.
