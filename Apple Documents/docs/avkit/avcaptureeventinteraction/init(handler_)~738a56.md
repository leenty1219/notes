---
title: "init(handler:)"
path: /documentation/avkit/avcaptureeventinteraction/init(handler:)
url: https://developer.apple.com/documentation/avkit/avcaptureeventinteraction/init(handler:)
kind: init
module: AVKit
platforms: "iOS 17.2+, iPadOS 17.2+, Mac Catalyst 17.2+"
---

# init(handler:)

*Initializer*

Creates a capture event interaction with a handler that responds to presses of hardware buttons.

**Availability:** iOS 17.2+, iPadOS 17.2+, Mac Catalyst 17.2+

```swift
init(handler: @escaping (AVCaptureEvent) -> Void)
```

## Parameters

- `handler`: An event handler the system calls when a person performs a primary or secondary capture event.

## See Also

### Creating an interaction

- [`init(primary:secondary:)`](init(primary_secondary_)~07df25.md) — Creates a capture event interaction with handlers that respond independently to presses of hardware buttons.
