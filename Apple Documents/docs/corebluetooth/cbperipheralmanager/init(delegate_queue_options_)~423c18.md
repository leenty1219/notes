---
title: "init(delegate:queue:options:)"
path: /documentation/corebluetooth/cbperipheralmanager/init(delegate:queue:options:)
url: https://developer.apple.com/documentation/corebluetooth/cbperipheralmanager/init(delegate:queue:options:)
kind: init
module: Core Bluetooth
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+"
---

# init(delegate:queue:options:)

*Initializer*

Initializes the peripheral manager with a specified delegate, dispatch queue, and initialization options.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+

```swift
init(delegate: (any CBPeripheralManagerDelegate)?, queue: dispatch_queue_t?, options: [String : Any]? = nil)
```

## Parameters

- `delegate`: The delegate to receive the peripheral role events.
- `queue`: The dispatch queue for dispatching the peripheral role events. If the value is `nil`, the peripheral manager dispatches peripheral role events using the main queue.
- `options`: An optional dictionary containing initialization options for a peripheral manager. For available options, see [Peripheral Manager Initialization Options](../peripheral-manager-initialization-options.md).

## Return Value

Returns a newly initialized peripheral manager.

## Discussion

This method is the designated initializer for the [`CBPeripheralManager`](../cbperipheralmanager.md) class.

## See Also

### Initializing a Peripheral Manager

- [`init()`](init().md) — Initializes the peripheral manager without a delegate.
- [`init(delegate:queue:)`](init(delegate_queue_)~7a8c2a.md) — Initializes the peripheral manager with a specified delegate and dispatch queue.
- [`delegate`](delegate.md) — The delegate object specified to receive peripheral events.
- [Peripheral Manager Initialization Options](../peripheral-manager-initialization-options.md) — Keys used to specify options when creating a peripheral manager.
