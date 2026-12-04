---
title: "properties"
path: /documentation/corebluetooth/cbmutablecharacteristic/properties
url: https://developer.apple.com/documentation/corebluetooth/cbmutablecharacteristic/properties
kind: property
module: Core Bluetooth
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# properties

*Instance Property*

The properties of the characteristic.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var properties: CBCharacteristicProperties { get set }
```

## Discussion

The properties of a characteristic determine the access to and use of the characteristic’s value and descriptors. For a list of the possible values representing the properties of a characteristic, see the [`CBCharacteristicProperties`](../cbcharacteristicproperties.md) enumeration in [`CBCharacteristic`](../cbcharacteristic.md). However, you can’t use the [`broadcast`](../cbcharacteristicproperties/broadcast.md) and [`extendedProperties`](../cbcharacteristicproperties/extendedproperties.md) characteristic properties when creating a mutable characteristic.

## See Also

### Managing a Mutable Characteristic

- [`value`](value.md) — The value of the characteristic.
- [`descriptors`](descriptors.md) — An array of the characteristic’s descriptors.
- [`permissions`](permissions.md) — The permissions of the characteristic value.
- [`CBAttributePermissions`](../cbattributepermissions.md) — Values that represent the read, write, and encryption permissions for a characteristic’s value.
- [`subscribedCentrals`](subscribedcentrals.md) — A list of centrals that are currently subscribed to the characteristic’s value.
