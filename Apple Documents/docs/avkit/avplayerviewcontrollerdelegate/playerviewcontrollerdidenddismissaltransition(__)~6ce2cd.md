---
title: "playerViewControllerDidEndDismissalTransition(_:)"
path: /documentation/avkit/avplayerviewcontrollerdelegate/playerviewcontrollerdidenddismissaltransition(_:)
url: https://developer.apple.com/documentation/avkit/avplayerviewcontrollerdelegate/playerviewcontrollerdidenddismissaltransition(_:)
kind: method
module: AVKit
platforms: "tvOS 11.0+"
---

# playerViewControllerDidEndDismissalTransition(_:)

*Instance Method*

Tells the delegate when the player view controller ends its dismissal transition.

**Availability:** tvOS 11.0+

```swift
optional func playerViewControllerDidEndDismissalTransition(_ playerViewController: AVPlayerViewController)
```

## Parameters

- `playerViewController`: The player view controller.

## See Also

### Dismissing the player view controller

- [`playerViewControllerShouldDismiss(_:)`](playerviewcontrollershoulddismiss(__)~7e6bce.md) — Asks the delegate object whether the player view controller dismisses itself upon request.
- [`playerViewControllerWillBeginDismissalTransition(_:)`](playerviewcontrollerwillbegindismissaltransition(__)~6fbcd4.md) — Tells the delegate when the player view controller is about to start its dismissal transition.
