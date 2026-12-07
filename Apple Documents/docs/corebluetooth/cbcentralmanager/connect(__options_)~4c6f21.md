---
title: "connect(_:options:)"
path: /documentation/corebluetooth/cbcentralmanager/connect(_:options:)
url: https://developer.apple.com/documentation/corebluetooth/cbcentralmanager/connect(_:options:)
kind: method
module: Core Bluetooth
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# connect(_:options:)

*Instance Method*

Establishes a local connection to a peripheral.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func connect(_ peripheral: CBPeripheral, options: [String : Any]? = nil)
```

## Parameters

- `peripheral`: The peripheral to which the central is attempting to connect.
- `options`: A dictionary to customize the behavior of the connection. For available options, see [Peripheral Connection Options](../peripheral-connection-options.md).

## Discussion

After successfully establishing a local connection to a peripheral, the central manager object calls the [`centralManager(_:didConnect:)`](../cbcentralmanagerdelegate/centralmanager(__didconnect_)~79e12b.md) method of its delegate object. If the connection attempt fails, the central manager object calls the [`centralManager(_:didFailToConnect:error:)`](../cbcentralmanagerdelegate/centralmanager(__didfailtoconnect_error_)~481415.md) method of its delegate object instead. Attempts to connect to a peripheral don’t time out. To explicitly cancel a pending connection to a peripheral, call the [`cancelPeripheralConnection(_:)`](cancelperipheralconnection(__)~54e8af.md) method. Deallocating `peripheral` also implicitly calls [`cancelPeripheralConnection(_:)`](cancelperipheralconnection(__)~54e8af.md).

## See Also

### Establishing or Canceling Connections with Peripherals

- [Peripheral Connection Options](../peripheral-connection-options.md) — Keys used to pass options when connecting to a peripheral.
- [`cancelPeripheralConnection(_:)`](cancelperipheralconnection(__)~54e8af.md) — Cancels an active or pending local connection to a peripheral.
