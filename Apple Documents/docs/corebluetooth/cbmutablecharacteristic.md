---
title: "CBMutableCharacteristic"
path: /documentation/corebluetooth/cbmutablecharacteristic
url: https://developer.apple.com/documentation/corebluetooth/cbmutablecharacteristic
kind: class
module: Core Bluetooth
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CBMutableCharacteristic

*Class*

A characteristic of a local peripheral’s service.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class CBMutableCharacteristic
```

## Overview

[`CBMutableCharacteristic`](cbmutablecharacteristic.md) objects represent the characteristics of a local peripheral’s service. This class adds write access to many of the properties in the [`CBCharacteristic`](cbcharacteristic.md) class, which it inherits from.

You use this class to create a characteristic and to set its properties and permissions as desired. After you create and add a characteristic to a local service, you can publish it (and the service) to the peripheral’s local database with the [`add(_:)`](cbperipheralmanager/add(__)~29d7c7.md) method of the [`CBPeripheralManager`](cbperipheralmanager.md) class. After you publish a characteristic, Core Bluetooth caches the characteristic and you can’t make changes to it.

## Topics

### Creating a Mutable Characteristic

- [`init(type:properties:value:permissions:)`](cbmutablecharacteristic/init(type_properties_value_permissions_)~076392.md) — Creates a mutable characteristic with specified permissions, properties, and value.

### Managing a Mutable Characteristic

- [`value`](cbmutablecharacteristic/value.md) — The value of the characteristic.
- [`descriptors`](cbmutablecharacteristic/descriptors.md) — An array of the characteristic’s descriptors.
- [`properties`](cbmutablecharacteristic/properties.md) — The properties of the characteristic.
- [`permissions`](cbmutablecharacteristic/permissions.md) — The permissions of the characteristic value.
- [`CBAttributePermissions`](cbattributepermissions.md) — Values that represent the read, write, and encryption permissions for a characteristic’s value.
- [`subscribedCentrals`](cbmutablecharacteristic/subscribedcentrals.md) — A list of centrals that are currently subscribed to the characteristic’s value.

## Relationships

### Inherits From

- [`CBCharacteristic`](cbcharacteristic.md) — A characteristic of a remote peripheral’s service.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Services

- [`CBService`](cbservice.md) — A collection of data and associated behaviors that accomplish a function or feature of a device.
- [`CBMutableService`](cbmutableservice.md) — A service with writeable property values.
- [`CBCharacteristic`](cbcharacteristic.md) — A characteristic of a remote peripheral’s service.
- [`CBDescriptor`](cbdescriptor.md) — An object that provides further information about a remote peripheral’s characteristic.
- [`CBMutableDescriptor`](cbmutabledescriptor.md) — An object that provides additional information about a local peripheral’s characteristic.
