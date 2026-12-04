---
title: "centralManager(_:connectionEventDidOccur:for:)"
path: /documentation/corebluetooth/cbcentralmanagerdelegate/centralmanager(_:connectioneventdidoccur:for:)
url: https://developer.apple.com/documentation/corebluetooth/cbcentralmanagerdelegate/centralmanager(_:connectioneventdidoccur:for:)
kind: method
module: Core Bluetooth
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# centralManager(_:connectionEventDidOccur:for:)

*Instance Method*

Tells the delegate that a connection event occurred which matches the registered options.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
optional func centralManager(_ central: CBCentralManager, connectionEventDidOccur event: CBConnectionEvent, for peripheral: CBPeripheral)
```

## Discussion

The manager calls this method when it observes a connection event that matches the options provided to [`registerForConnectionEvents(options:)`](../cbcentralmanager/registerforconnectionevents(options_)~978246.md).

## See Also

### Monitoring Connections with Peripherals

- [`centralManager(_:didConnect:)`](centralmanager(__didconnect_)~79e12b.md) — Tells the delegate that the central manager connected to a peripheral.
- [`centralManager(_:didDisconnectPeripheral:error:)`](centralmanager(__diddisconnectperipheral_error_)~548737.md) — Tells the delegate that the central manager disconnected from a peripheral.
- [`centralManager(_:didFailToConnect:error:)`](centralmanager(__didfailtoconnect_error_)~481415.md) — Tells the delegate the central manager failed to create a connection with a peripheral.
