---
title: "playerViewControllerWillBeginDismissalTransition(_:)"
path: /documentation/avkit/avplayerviewcontrollerdelegate/playerviewcontrollerwillbegindismissaltransition(_:)
url: https://developer.apple.com/documentation/avkit/avplayerviewcontrollerdelegate/playerviewcontrollerwillbegindismissaltransition(_:)
kind: method
module: AVKit
platforms: "tvOS 11.0+"
---

# playerViewControllerWillBeginDismissalTransition(_:)

*Instance Method*

Tells the delegate when the player view controller is about to start its dismissal transition.

**Availability:** tvOS 11.0+

```swift
optional func playerViewControllerWillBeginDismissalTransition(_ playerViewController: AVPlayerViewController)
```

## Parameters

- `playerViewController`: The player view controller.

## See Also

### Dismissing the player view controller

- [`playerViewControllerShouldDismiss(_:)`](playerviewcontrollershoulddismiss(__)~7e6bce.md) — Asks the delegate object whether the player view controller dismisses itself upon request.
- [`playerViewControllerDidEndDismissalTransition(_:)`](playerviewcontrollerdidenddismissaltransition(__)~6ce2cd.md) — Tells the delegate when the player view controller ends its dismissal transition.
