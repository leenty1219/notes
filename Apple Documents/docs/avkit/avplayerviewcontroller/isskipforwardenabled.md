---
title: "isSkipForwardEnabled"
path: /documentation/avkit/avplayerviewcontroller/isskipforwardenabled
url: https://developer.apple.com/documentation/avkit/avplayerviewcontroller/isskipforwardenabled
kind: property
module: AVKit
platforms: "tvOS 10.0+"
---

# isSkipForwardEnabled

*Instance Property*

A Boolean value that indicates whether forward-skipping is available.

**Availability:** tvOS 10.0+

```swift
var isSkipForwardEnabled: Bool { get set }
```

## Discussion

This property affects the appearance of the forward-skipping indicator. The value you set for the player view controller’s [`skippingBehavior`](skippingbehavior.md) property determines its forward-skipping behavior.

## See Also

### Configuring skipping behavior

- [`isSkipBackwardEnabled`](isskipbackwardenabled.md) — A Boolean value that indicates whether backward-skipping is available.
- [`skippingBehavior`](skippingbehavior.md) — The behavior that skipping gestures perform.
- [`AVPlayerViewControllerSkippingBehavior`](../avplayerviewcontrollerskippingbehavior.md) — Constants that represent the player view controller’s skipping behavior.
