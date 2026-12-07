---
title: "playerViewControllerShouldDismiss(_:)"
path: /documentation/avkit/avplayerviewcontrollerdelegate/playerviewcontrollershoulddismiss(_:)
url: https://developer.apple.com/documentation/avkit/avplayerviewcontrollerdelegate/playerviewcontrollershoulddismiss(_:)
kind: method
module: AVKit
platforms: "tvOS 11.0+"
---

# playerViewControllerShouldDismiss(_:)

*Instance Method*

Asks the delegate object whether the player view controller dismisses itself upon request.

**Availability:** tvOS 11.0+

```swift
optional func playerViewControllerShouldDismiss(_ playerViewController: AVPlayerViewController) -> Bool
```

## Parameters

- `playerViewController`: The player view controller.

## Return Value

`true` if the player view controller should dismiss itself; otherwise `false`.

## Discussion

If allowed, the player view controller dismisses itself with animation. If you’ve embedded the player view controller in another view, the delegate may need to manually dismiss the view controller.

## See Also

### Dismissing the player view controller

- [`playerViewControllerWillBeginDismissalTransition(_:)`](playerviewcontrollerwillbegindismissaltransition(__)~6fbcd4.md) — Tells the delegate when the player view controller is about to start its dismissal transition.
- [`playerViewControllerDidEndDismissalTransition(_:)`](playerviewcontrollerdidenddismissaltransition(__)~6ce2cd.md) — Tells the delegate when the player view controller ends its dismissal transition.
