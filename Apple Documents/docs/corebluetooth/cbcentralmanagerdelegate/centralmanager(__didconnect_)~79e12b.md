---
title: "centralManager(_:didConnect:)"
path: /documentation/corebluetooth/cbcentralmanagerdelegate/centralmanager(_:didconnect:)
url: https://developer.apple.com/documentation/corebluetooth/cbcentralmanagerdelegate/centralmanager(_:didconnect:)
kind: method
module: Core Bluetooth
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# centralManager(_:didConnect:)

*Instance Method*

Tells the delegate that the central manager connected to a peripheral.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
optional func centralManager(_ central: CBCentralManager, didConnect peripheral: CBPeripheral)
```

## Parameters

- `central`: The central manager that provides this information.
- `peripheral`: The now-connected peripheral.

## Discussion

The manager invokes this method when a call to [`connect(_:options:)`](../cbcentralmanager/connect(__options_)~4c6f21.md) succeeds. You typically implement this method to set the peripheral’s delegate and discover its services.

For more information, see [Core Bluetooth Programming Guide](https://developer.apple.com/library/archive/documentation/NetworkingInternetWeb/Conceptual/CoreBluetooth_concepts/AboutCoreBluetooth/Introduction.html#//apple_ref/doc/uid/TP40013257).

## See Also

### Monitoring Connections with Peripherals

- [`centralManager(_:didDisconnectPeripheral:error:)`](centralmanager(__diddisconnectperipheral_error_)~548737.md) — Tells the delegate that the central manager disconnected from a peripheral.
- [`centralManager(_:didFailToConnect:error:)`](centralmanager(__didfailtoconnect_error_)~481415.md) — Tells the delegate the central manager failed to create a connection with a peripheral.
- [`centralManager(_:connectionEventDidOccur:for:)`](centralmanager(__connectioneventdidoccur_for_)~762518.md) — Tells the delegate that a connection event occurred which matches the registered options.
