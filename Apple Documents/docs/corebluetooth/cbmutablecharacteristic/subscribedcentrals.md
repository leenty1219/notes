---
title: "subscribedCentrals"
path: /documentation/corebluetooth/cbmutablecharacteristic/subscribedcentrals
url: https://developer.apple.com/documentation/corebluetooth/cbmutablecharacteristic/subscribedcentrals
kind: property
module: Core Bluetooth
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# subscribedCentrals

*Instance Property*

A list of centrals that are currently subscribed to the characteristic’s value.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var subscribedCentrals: [CBCentral]? { get }
```

## Discussion

The value of this property is an array of [`CBCentral`](../cbcentral.md) objects that currently subscribe to the characteristic’s value. The array is empty if the characteristic isn’t configured to support notifications or indications. Even if the characteristic’s configuration supports notifications or indications, the array is empty if centrals aren’t subscribing to the characteristic’s value.

## Topics

### Related Documentation

- [`updateValue(_:for:onSubscribedCentrals:)`](../cbperipheralmanager/updatevalue(__for_onsubscribedcentrals_)~789d68.md) — Send an updated characteristic value to one or more subscribed centrals, using a notification or indication.

## See Also

### Managing a Mutable Characteristic

- [`value`](value.md) — The value of the characteristic.
- [`descriptors`](descriptors.md) — An array of the characteristic’s descriptors.
- [`properties`](properties.md) — The properties of the characteristic.
- [`permissions`](permissions.md) — The permissions of the characteristic value.
- [`CBAttributePermissions`](../cbattributepermissions.md) — Values that represent the read, write, and encryption permissions for a characteristic’s value.
