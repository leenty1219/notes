---
title: "centralManager(_:didDisconnectPeripheral:error:)"
path: /documentation/corebluetooth/cbcentralmanagerdelegate/centralmanager(_:diddisconnectperipheral:error:)
url: https://developer.apple.com/documentation/corebluetooth/cbcentralmanagerdelegate/centralmanager(_:diddisconnectperipheral:error:)
kind: method
module: Core Bluetooth
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# centralManager(_:didDisconnectPeripheral:error:)

*Instance Method*

Tells the delegate that the central manager disconnected from a peripheral.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
optional func centralManager(_ central: CBCentralManager, didDisconnectPeripheral peripheral: CBPeripheral, error: (any Error)?)
```

## Parameters

- `central`: The central manager that provides this information.
- `peripheral`: The now-disconnected peripheral.
- `error`: The cause of the failure, or `nil` if no error occurred.

## Discussion

The manager invokes this method when disconnecting a peripheral previously connected with the [`connect(_:options:)`](../cbcentralmanager/connect(__options_)~4c6f21.md) method. The error parameter contains the reason for the disconnection, unless the disconnect resulted from a call to [`cancelPeripheralConnection(_:)`](../cbcentralmanager/cancelperipheralconnection(__)~54e8af.md). After this method executes, the peripheral device’s [`CBPeripheralDelegate`](../cbperipheraldelegate.md) object receives no further method calls.

All services, characteristics, and characteristic descriptors a peripheral become invalidated after it disconnects.

## See Also

### Monitoring Connections with Peripherals

- [`centralManager(_:didConnect:)`](centralmanager(__didconnect_)~79e12b.md) — Tells the delegate that the central manager connected to a peripheral.
- [`centralManager(_:didFailToConnect:error:)`](centralmanager(__didfailtoconnect_error_)~481415.md) — Tells the delegate the central manager failed to create a connection with a peripheral.
- [`centralManager(_:connectionEventDidOccur:for:)`](centralmanager(__connectioneventdidoccur_for_)~762518.md) — Tells the delegate that a connection event occurred which matches the registered options.
