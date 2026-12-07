---
title: "write"
path: /documentation/corebluetooth/cbcharacteristicproperties/write
url: https://developer.apple.com/documentation/corebluetooth/cbcharacteristicproperties/write
kind: property
module: Core Bluetooth
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 4.0+"
---

# write

*Type Property*

A property that indicates a peripheral can write the characteristic’s value, with a response to indicate that the write succeeded.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 4.0+

```swift
static var write: CBCharacteristicProperties { get }
```

## Discussion

If a characteristic has this property set, it returns an error to the central when it fails to write the characteristic’s value. This property allows writing values characteristic that are longer than those permitted by the [`writeWithoutResponse`](writewithoutresponse.md) constant. Use the [`writeValue(_:for:type:)`](../cbperipheral/writevalue(__for_type_)~0dba7d.md) method of the [`CBPeripheral`](../cbperipheral.md) class to write to a characteristic’s value, using the [`CBCharacteristicWriteType.withResponse`](../cbcharacteristicwritetype/withresponse.md) constant as the parameter for `type`.

## See Also

### Characteristic Properties

- [`broadcast`](broadcast.md) — A property that indicates the characteristic can broadcast its value using a characteristic configuration descriptor.
- [`read`](read.md) — A property that indicates a peripheral can read the characteristic’s value.
- [`writeWithoutResponse`](writewithoutresponse.md) — A property that indicates a peripheral can write the characteristic’s value, without a response to indicate that the write succeeded.
- [`notify`](notify.md) — A property that indicates the peripheral permits notifications of the characteristic’s value, without a response from the central to indicate receipt of the notification.
- [`indicate`](indicate.md) — A property that indicates the peripheral permits notifications of the characteristic’s value, with a response from the central to indicate receipt of the notification.
- [`authenticatedSignedWrites`](authenticatedsignedwrites.md) — A property that indicates the perhipheral allows signed writes of the characteristic’s value, without a response to indicate the write succeeded.
- [`extendedProperties`](extendedproperties.md) — A property that indicates the characteristic defines additional properties in the extended properties descriptor.
- [`notifyEncryptionRequired`](notifyencryptionrequired.md) — A property that indicates that only trusted devices can enable notifications of the characteristic’s value.
- [`indicateEncryptionRequired`](indicateencryptionrequired.md) — A property that indicates only trusted devices can enable indications of the characteristic’s value.
