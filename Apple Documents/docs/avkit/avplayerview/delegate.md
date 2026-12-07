---
title: "delegate"
path: /documentation/avkit/avplayerview/delegate
url: https://developer.apple.com/documentation/avkit/avplayerview/delegate
kind: property
module: AVKit
platforms: "macOS 12.0+"
---

# delegate

*Instance Property*

The player view’s delegate object.

**Availability:** macOS 12.0+

```swift
weak var delegate: (any AVPlayerViewDelegate)? { get set }
```

## See Also

### Setting the delegate object

- [`AVPlayerViewDelegate`](../avplayerviewdelegate.md) — A protocol that defines the methods to implement to participate in the player view’s full-screen presentation life cycle.
