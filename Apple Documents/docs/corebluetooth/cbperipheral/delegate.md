---
title: "delegate"
path: /documentation/corebluetooth/cbperipheral/delegate
url: https://developer.apple.com/documentation/corebluetooth/cbperipheral/delegate
kind: property
module: Core Bluetooth
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# delegate

*Instance Property*

The delegate object specified to receive peripheral events.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
weak var delegate: (any CBPeripheralDelegate)? { get set }
```

## Discussion

For information about how to implement your peripheral delegate, see [`CBPeripheralDelegate`](../cbperipheraldelegate.md).

## See Also

### Identifying a Peripheral

- [`name`](name.md) — The name of the peripheral.
