---
title: "CBCentralManagerRestoredStateScanServicesKey"
path: /documentation/corebluetooth/cbcentralmanagerrestoredstatescanserviceskey
url: https://developer.apple.com/documentation/corebluetooth/cbcentralmanagerrestoredstatescanserviceskey
kind: var
module: Core Bluetooth
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CBCentralManagerRestoredStateScanServicesKey

*Global Variable*

An array of service IDs for use when restoring state.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
let CBCentralManagerRestoredStateScanServicesKey: String
```

## Discussion

The value associated with this key is an [`NSArray`](../foundation/nsarray.md) of service UUIDs (represented by [`CBUUID`](cbuuid.md) objects) containing all the services the central manager was scanning for at the time the system stopped the app.

## See Also

### State Restoration Options

- [`CBCentralManagerRestoredStatePeripheralsKey`](cbcentralmanagerrestoredstateperipheralskey.md) — An array of peripherals for use when restoring the state of a central manager.
- [`CBCentralManagerRestoredStateScanOptionsKey`](cbcentralmanagerrestoredstatescanoptionskey.md) — A dictionary of peripheral scan options for use when restoring state.
