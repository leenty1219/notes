---
title: "CBCharacteristicProperties"
path: /documentation/corebluetooth/cbcharacteristicproperties
url: https://developer.apple.com/documentation/corebluetooth/cbcharacteristicproperties
kind: struct
module: Core Bluetooth
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 4.0+"
---

# CBCharacteristicProperties

*Structure*

Values that represent the possible properties of a characteristic.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 4.0+

```swift
struct CBCharacteristicProperties
```

## Overview

Since you can combine characteristic properties, a characteristic may have multiple property values set.

## Topics

### Creating a Characteristic Properties Instance

- [`init(rawValue:)`](cbcharacteristicproperties/init(rawvalue_)~856649.md) — Creates a characteristic properties instance from the given raw value.

### Characteristic Properties

- [`broadcast`](cbcharacteristicproperties/broadcast.md) — A property that indicates the characteristic can broadcast its value using a characteristic configuration descriptor.
- [`read`](cbcharacteristicproperties/read.md) — A property that indicates a peripheral can read the characteristic’s value.
- [`writeWithoutResponse`](cbcharacteristicproperties/writewithoutresponse.md) — A property that indicates a peripheral can write the characteristic’s value, without a response to indicate that the write succeeded.
- [`write`](cbcharacteristicproperties/write.md) — A property that indicates a peripheral can write the characteristic’s value, with a response to indicate that the write succeeded.
- [`notify`](cbcharacteristicproperties/notify.md) — A property that indicates the peripheral permits notifications of the characteristic’s value, without a response from the central to indicate receipt of the notification.
- [`indicate`](cbcharacteristicproperties/indicate.md) — A property that indicates the peripheral permits notifications of the characteristic’s value, with a response from the central to indicate receipt of the notification.
- [`authenticatedSignedWrites`](cbcharacteristicproperties/authenticatedsignedwrites.md) — A property that indicates the perhipheral allows signed writes of the characteristic’s value, without a response to indicate the write succeeded.
- [`extendedProperties`](cbcharacteristicproperties/extendedproperties.md) — A property that indicates the characteristic defines additional properties in the extended properties descriptor.
- [`notifyEncryptionRequired`](cbcharacteristicproperties/notifyencryptionrequired.md) — A property that indicates that only trusted devices can enable notifications of the characteristic’s value.
- [`indicateEncryptionRequired`](cbcharacteristicproperties/indicateencryptionrequired.md) — A property that indicates only trusted devices can enable indications of the characteristic’s value.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`ExpressibleByArrayLiteral`](../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`OptionSet`](../swift/optionset.md) — A type that presents a mathematical set interface to a bit set.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SetAlgebra`](../swift/setalgebra.md) — A type that provides mathematical set operations.

## See Also

### Accessing Characteristic Data

- [`value`](cbcharacteristic/value.md) — The value of the characteristic.
- [`descriptors`](cbcharacteristic/descriptors.md) — A list of the descriptors discovered in this characteristic.
- [`properties`](cbcharacteristic/properties.md) — The properties of the characteristic.
- [`isNotifying`](cbcharacteristic/isnotifying.md) — A Boolean value that indicates whether the characteristic is currently notifying a subscribed central of its value.
- [`isBroadcasted`](cbcharacteristic/isbroadcasted.md) — A Boolean value that indicates whether the characteristic the service broadcasts this characteristic.
