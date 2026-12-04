---
title: "init(delegate:queue:)"
path: /documentation/corebluetooth/cbperipheralmanager/init(delegate:queue:)
url: https://developer.apple.com/documentation/corebluetooth/cbperipheralmanager/init(delegate:queue:)
kind: init
module: Core Bluetooth
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.9+"
---

# init(delegate:queue:)

*Initializer*

Initializes the peripheral manager with a specified delegate and dispatch queue.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.9+

```swift
convenience init(delegate: (any CBPeripheralManagerDelegate)?, queue: dispatch_queue_t?)
```

## Parameters

- `delegate`: The delegate to receive the peripheral role events.
- `queue`: The dispatch queue for dispatching the peripheral role events. If the value is `nil`, the peripheral manager dispatches peripheral role events using the main queue.

## Return Value

Returns a newly initialized peripheral manager.

## Discussion

For more information, see [Core Bluetooth Programming Guide](https://developer.apple.com/library/archive/documentation/NetworkingInternetWeb/Conceptual/CoreBluetooth_concepts/AboutCoreBluetooth/Introduction.html#//apple_ref/doc/uid/TP40013257).

## See Also

### Initializing a Peripheral Manager

- [`init()`](init().md) — Initializes the peripheral manager without a delegate.
- [`init(delegate:queue:options:)`](init(delegate_queue_options_)~423c18.md) — Initializes the peripheral manager with a specified delegate, dispatch queue, and initialization options.
- [`delegate`](delegate.md) — The delegate object specified to receive peripheral events.
- [Peripheral Manager Initialization Options](../peripheral-manager-initialization-options.md) — Keys used to specify options when creating a peripheral manager.
