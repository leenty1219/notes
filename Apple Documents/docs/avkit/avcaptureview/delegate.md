---
title: "delegate"
path: /documentation/avkit/avcaptureview/delegate
url: https://developer.apple.com/documentation/avkit/avcaptureview/delegate
kind: property
module: AVKit
platforms: "macOS 10.10+"
---

# delegate

*Instance Property*

The capture view’s delegate object.

**Availability:** macOS 10.10+

```swift
weak var delegate: (any AVCaptureViewDelegate)? { get set }
```

## Discussion

The capture view disables the start recording button if you don’t provide a delegate object.

## See Also

### Configuring the delegate

- [`AVCaptureViewDelegate`](../avcaptureviewdelegate.md) — The protocol that defines the methods you can implement to respond to capture view events.
