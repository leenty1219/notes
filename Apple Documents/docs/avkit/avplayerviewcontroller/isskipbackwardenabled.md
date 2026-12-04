---
title: "isSkipBackwardEnabled"
path: /documentation/avkit/avplayerviewcontroller/isskipbackwardenabled
url: https://developer.apple.com/documentation/avkit/avplayerviewcontroller/isskipbackwardenabled
kind: property
module: AVKit
platforms: "tvOS 10.0+"
---

# isSkipBackwardEnabled

*Instance Property*

A Boolean value that indicates whether backward-skipping is available.

**Availability:** tvOS 10.0+

```swift
var isSkipBackwardEnabled: Bool { get set }
```

## Discussion

This property affects the appearance of the backward-skipping indicator. The value you set for the player view controller’s [`skippingBehavior`](skippingbehavior.md) property determines its backward-skipping behavior.

## See Also

### Configuring skipping behavior

- [`isSkipForwardEnabled`](isskipforwardenabled.md) — A Boolean value that indicates whether forward-skipping is available.
- [`skippingBehavior`](skippingbehavior.md) — The behavior that skipping gestures perform.
- [`AVPlayerViewControllerSkippingBehavior`](../avplayerviewcontrollerskippingbehavior.md) — Constants that represent the player view controller’s skipping behavior.
