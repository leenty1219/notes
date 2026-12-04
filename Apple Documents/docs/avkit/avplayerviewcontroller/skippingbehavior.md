---
title: "skippingBehavior"
path: /documentation/avkit/avplayerviewcontroller/skippingbehavior
url: https://developer.apple.com/documentation/avkit/avplayerviewcontroller/skippingbehavior
kind: property
module: AVKit
platforms: "tvOS 10.0+"
---

# skippingBehavior

*Instance Property*

The behavior that skipping gestures perform.

**Availability:** tvOS 10.0+

```swift
var skippingBehavior: AVPlayerViewControllerSkippingBehavior { get set }
```

## Discussion

This property lets you override the default skipping behavior in tvOS, which is to skip forward or backward 10 seconds when a user presses the right or left sides, respectively, of the Touch surface on the Siri Remote.

## See Also

### Configuring skipping behavior

- [`isSkipForwardEnabled`](isskipforwardenabled.md) — A Boolean value that indicates whether forward-skipping is available.
- [`isSkipBackwardEnabled`](isskipbackwardenabled.md) — A Boolean value that indicates whether backward-skipping is available.
- [`AVPlayerViewControllerSkippingBehavior`](../avplayerviewcontrollerskippingbehavior.md) — Constants that represent the player view controller’s skipping behavior.
