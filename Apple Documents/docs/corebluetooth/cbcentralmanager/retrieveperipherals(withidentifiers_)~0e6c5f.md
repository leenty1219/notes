---
title: "retrievePeripherals(withIdentifiers:)"
path: /documentation/corebluetooth/cbcentralmanager/retrieveperipherals(withidentifiers:)
url: https://developer.apple.com/documentation/corebluetooth/cbcentralmanager/retrieveperipherals(withidentifiers:)
kind: method
module: Core Bluetooth
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# retrievePeripherals(withIdentifiers:)

*Instance Method*

Returns a list of known peripherals by their identifiers.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func retrievePeripherals(withIdentifiers identifiers: [UUID]) -> [CBPeripheral]
```

## Parameters

- `identifiers`: A list of peripheral identifiers (represented by [`NSUUID`](../../foundation/nsuuid.md) objects) from which [`CBPeripheral`](../cbperipheral.md) objects can be retrieved.

## Return Value

A list of peripherals that the central manager is able to match to the provided identifiers.

## See Also

### Retrieving Lists of Peripherals

- [`retrieveConnectedPeripherals(withServices:)`](retrieveconnectedperipherals(withservices_)~1209ee.md) — Returns a list of the peripherals connected to the system whose services match a given set of criteria.
