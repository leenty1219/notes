---
title: "delegate"
path: /documentation/corebluetooth/cbperipheralmanager/delegate
url: https://developer.apple.com/documentation/corebluetooth/cbperipheralmanager/delegate
kind: property
module: Core Bluetooth
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# delegate

*Instance Property*

The delegate object specified to receive peripheral events.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
weak var delegate: (any CBPeripheralManagerDelegate)? { get set }
```

## Discussion

For information about how to implement your peripheral manager delegate, see [`CBPeripheralManagerDelegate`](../cbperipheralmanagerdelegate.md).

## See Also

### Initializing a Peripheral Manager

- [`init()`](init().md) — Initializes the peripheral manager without a delegate.
- [`init(delegate:queue:)`](init(delegate_queue_)~7a8c2a.md) — Initializes the peripheral manager with a specified delegate and dispatch queue.
- [`init(delegate:queue:options:)`](init(delegate_queue_options_)~423c18.md) — Initializes the peripheral manager with a specified delegate, dispatch queue, and initialization options.
- [Peripheral Manager Initialization Options](../peripheral-manager-initialization-options.md) — Keys used to specify options when creating a peripheral manager.
