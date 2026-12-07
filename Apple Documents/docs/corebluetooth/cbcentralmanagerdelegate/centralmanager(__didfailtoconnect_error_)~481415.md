---
title: "centralManager(_:didFailToConnect:error:)"
path: /documentation/corebluetooth/cbcentralmanagerdelegate/centralmanager(_:didfailtoconnect:error:)
url: https://developer.apple.com/documentation/corebluetooth/cbcentralmanagerdelegate/centralmanager(_:didfailtoconnect:error:)
kind: method
module: Core Bluetooth
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# centralManager(_:didFailToConnect:error:)

*Instance Method*

Tells the delegate the central manager failed to create a connection with a peripheral.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
optional func centralManager(_ central: CBCentralManager, didFailToConnect peripheral: CBPeripheral, error: (any Error)?)
```

## Parameters

- `central`: The central manager that provides this information.
- `peripheral`: The peripheral that failed to connect.
- `error`: The cause of the failure, or `nil` if no error occurred.

## Discussion

The manager invokes this method when a connection initiated with the [`connect(_:options:)`](../cbcentralmanager/connect(__options_)~4c6f21.md) method fails to complete. Because connection attempts don’t time out, a failed connection usually indicates a transient issue, in which case you may attempt connecting to the peripheral again.

## See Also

### Monitoring Connections with Peripherals

- [`centralManager(_:didConnect:)`](centralmanager(__didconnect_)~79e12b.md) — Tells the delegate that the central manager connected to a peripheral.
- [`centralManager(_:didDisconnectPeripheral:error:)`](centralmanager(__diddisconnectperipheral_error_)~548737.md) — Tells the delegate that the central manager disconnected from a peripheral.
- [`centralManager(_:connectionEventDidOccur:for:)`](centralmanager(__connectioneventdidoccur_for_)~762518.md) — Tells the delegate that a connection event occurred which matches the registered options.
