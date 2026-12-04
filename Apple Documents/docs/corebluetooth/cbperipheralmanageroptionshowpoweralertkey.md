---
title: "CBPeripheralManagerOptionShowPowerAlertKey"
path: /documentation/corebluetooth/cbperipheralmanageroptionshowpoweralertkey
url: https://developer.apple.com/documentation/corebluetooth/cbperipheralmanageroptionshowpoweralertkey
kind: var
module: Core Bluetooth
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CBPeripheralManagerOptionShowPowerAlertKey

*Global Variable*

A Boolean value specifying whether the system should warn if Bluetooth is in the powered-off state when instantiating the peripheral manager.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
let CBPeripheralManagerOptionShowPowerAlertKey: String
```

## Discussion

The value for this key is an [`NSNumber`](../foundation/nsnumber.md). If the key isn’t specified, the default value is [`false`](../swift/false.md).

## See Also

### Initialization Options

- [`CBPeripheralManagerOptionRestoreIdentifierKey`](cbperipheralmanageroptionrestoreidentifierkey.md) — A string containing a unique identifier (UID) for the peripheral manager to instantiate.
