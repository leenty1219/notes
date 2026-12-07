---
title: "CBCentralManagerRestoredStatePeripheralsKey"
path: /documentation/corebluetooth/cbcentralmanagerrestoredstateperipheralskey
url: https://developer.apple.com/documentation/corebluetooth/cbcentralmanagerrestoredstateperipheralskey
kind: var
module: Core Bluetooth
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CBCentralManagerRestoredStatePeripheralsKey

*Global Variable*

An array of peripherals for use when restoring the state of a central manager.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
let CBCentralManagerRestoredStatePeripheralsKey: String
```

## Discussion

The value associated with this key is an [`NSArray`](../foundation/nsarray.md) of [`CBPeripheral`](cbperipheral.md) objects. The array contains all of the peripherals connected to the central manager (or had a pending connection) at the time the system stopped the app.

When possible, the system restores all information about a peripheral, including any discovered services, characteristics, characteristic descriptors, and characteristic notification states.

## See Also

### State Restoration Options

- [`CBCentralManagerRestoredStateScanServicesKey`](cbcentralmanagerrestoredstatescanserviceskey.md) — An array of service IDs for use when restoring state.
- [`CBCentralManagerRestoredStateScanOptionsKey`](cbcentralmanagerrestoredstatescanoptionskey.md) — A dictionary of peripheral scan options for use when restoring state.
