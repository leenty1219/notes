---
title: "broadcast"
path: /documentation/corebluetooth/cbcharacteristicproperties/broadcast
url: https://developer.apple.com/documentation/corebluetooth/cbcharacteristicproperties/broadcast
kind: property
module: Core Bluetooth
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 4.0+"
---

# broadcast

*Type Property*

A property that indicates the characteristic can broadcast its value using a characteristic configuration descriptor.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 4.0+

```swift
static var broadcast: CBCharacteristicProperties { get }
```

## Discussion

Don’t use this property for local characteristics published with the [`add(_:)`](../cbperipheralmanager/add(__)~29d7c7.md) method of the [`CBPeripheralManager`](../cbperipheralmanager.md) class. You can’t use this property when you initialize a new [`CBMutableCharacteristic`](../cbmutablecharacteristic.md) object with the [`init(type:properties:value:permissions:)`](../cbmutablecharacteristic/init(type_properties_value_permissions_)~076392.md) method of the [`CBMutableCharacteristic`](../cbmutablecharacteristic.md) class.

## See Also

### Characteristic Properties

- [`read`](read.md) — A property that indicates a peripheral can read the characteristic’s value.
- [`writeWithoutResponse`](writewithoutresponse.md) — A property that indicates a peripheral can write the characteristic’s value, without a response to indicate that the write succeeded.
- [`write`](write.md) — A property that indicates a peripheral can write the characteristic’s value, with a response to indicate that the write succeeded.
- [`notify`](notify.md) — A property that indicates the peripheral permits notifications of the characteristic’s value, without a response from the central to indicate receipt of the notification.
- [`indicate`](indicate.md) — A property that indicates the peripheral permits notifications of the characteristic’s value, with a response from the central to indicate receipt of the notification.
- [`authenticatedSignedWrites`](authenticatedsignedwrites.md) — A property that indicates the perhipheral allows signed writes of the characteristic’s value, without a response to indicate the write succeeded.
- [`extendedProperties`](extendedproperties.md) — A property that indicates the characteristic defines additional properties in the extended properties descriptor.
- [`notifyEncryptionRequired`](notifyencryptionrequired.md) — A property that indicates that only trusted devices can enable notifications of the characteristic’s value.
- [`indicateEncryptionRequired`](indicateencryptionrequired.md) — A property that indicates only trusted devices can enable indications of the characteristic’s value.
