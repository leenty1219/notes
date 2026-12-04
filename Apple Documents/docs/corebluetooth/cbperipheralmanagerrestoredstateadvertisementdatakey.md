---
title: "CBPeripheralManagerRestoredStateAdvertisementDataKey"
path: /documentation/corebluetooth/cbperipheralmanagerrestoredstateadvertisementdatakey
url: https://developer.apple.com/documentation/corebluetooth/cbperipheralmanagerrestoredstateadvertisementdatakey
kind: var
module: Core Bluetooth
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CBPeripheralManagerRestoredStateAdvertisementDataKey

*Global Variable*

A dictionary of restored advertising data.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
let CBPeripheralManagerRestoredStateAdvertisementDataKey: String
```

## Discussion

The value associated with this key is an [`NSDictionary`](../foundation/nsdictionary.md) that contains the data advertised by the peripheral manager at the time the system quit the app.

## See Also

### State Restoration Dictionary Keys

- [`CBPeripheralManagerRestoredStateServicesKey`](cbperipheralmanagerrestoredstateserviceskey.md) — An array of restored peripheral services.
