---
title: "init()"
path: /documentation/corebluetooth/cbperipheralmanager/init()
url: https://developer.apple.com/documentation/corebluetooth/cbperipheralmanager/init()
kind: init
module: Core Bluetooth
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init()

*Initializer*

Initializes the peripheral manager without a delegate.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
convenience init()
```

## See Also

### Initializing a Peripheral Manager

- [`init(delegate:queue:)`](init(delegate_queue_)~7a8c2a.md) — Initializes the peripheral manager with a specified delegate and dispatch queue.
- [`init(delegate:queue:options:)`](init(delegate_queue_options_)~423c18.md) — Initializes the peripheral manager with a specified delegate, dispatch queue, and initialization options.
- [`delegate`](delegate.md) — The delegate object specified to receive peripheral events.
- [Peripheral Manager Initialization Options](../peripheral-manager-initialization-options.md) — Keys used to specify options when creating a peripheral manager.
