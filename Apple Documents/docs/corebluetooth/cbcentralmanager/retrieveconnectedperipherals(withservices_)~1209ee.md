---
title: "retrieveConnectedPeripherals(withServices:)"
path: /documentation/corebluetooth/cbcentralmanager/retrieveconnectedperipherals(withservices:)
url: https://developer.apple.com/documentation/corebluetooth/cbcentralmanager/retrieveconnectedperipherals(withservices:)
kind: method
module: Core Bluetooth
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# retrieveConnectedPeripherals(withServices:)

*Instance Method*

Returns a list of the peripherals connected to the system whose services match a given set of criteria.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func retrieveConnectedPeripherals(withServices serviceUUIDs: [CBUUID]) -> [CBPeripheral]
```

## Parameters

- `serviceUUIDs`: A list of service UUIDs, represented by [`CBUUID`](../cbuuid.md) objects.

## Return Value

A list of the peripherals that are currently connected to the system and that contain any of the services specified in the `serviceUUID` parameter.

## Discussion

The list of connected peripherals can include those that other apps have connected. You need to connect these peripherals locally using the [`connect(_:options:)`](connect(__options_)~4c6f21.md) method before using them.

## See Also

### Retrieving Lists of Peripherals

- [`retrievePeripherals(withIdentifiers:)`](retrieveperipherals(withidentifiers_)~0e6c5f.md) — Returns a list of known peripherals by their identifiers.
