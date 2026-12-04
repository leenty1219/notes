---
title: "CBMutableDescriptor"
path: /documentation/corebluetooth/cbmutabledescriptor
url: https://developer.apple.com/documentation/corebluetooth/cbmutabledescriptor
kind: class
module: Core Bluetooth
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CBMutableDescriptor

*Class*

An object that provides additional information about a local peripheral’s characteristic.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class CBMutableDescriptor
```

## Overview

You use the [`CBMutableDescriptor`](cbmutabledescriptor.md) class to create a local characteristic descriptor. After you create a descriptor and associate it with a local characteristic, you can publish it to the peripheral’s local database using the [`add(_:)`](cbperipheralmanager/add(__)~29d7c7.md) method of the [`CBPeripheralManager`](cbperipheralmanager.md) class. This also publishes the characteristic and local service to which the descriptor belongs. After you publish a local descriptor, Core Bluetooth caches the descriptor and you can no longer make changes to it.

[`CBUUID`](cbuuid.md) details predefined descriptor types and their corresponding value types. That said, only two of these are currently supported when creating local, mutable descriptors: the characteristic user description descriptor and the characteristic format descriptor. [`CBUUID`](cbuuid.md) declares these as the constants [`CBUUIDCharacteristicUserDescriptionString`](cbuuidcharacteristicuserdescriptionstring.md) and [`CBUUIDCharacteristicFormatString`](cbuuidcharacteristicformatstring.md), respectively. The system automatically creates the extended properties descriptor and the client configuration descriptor, depending on the properties of the characteristic to which the descriptor belongs.

## Topics

### Creating a Mutable Descriptor

- [`init(type:value:)`](cbmutabledescriptor/init(type_value_)~226d6b.md) — Creates a mutable descriptor with a specified value.

## Relationships

### Inherits From

- [`CBDescriptor`](cbdescriptor.md) — An object that provides further information about a remote peripheral’s characteristic.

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
- [`CBMutableCharacteristic`](cbmutablecharacteristic.md) — A characteristic of a local peripheral’s service.
- [`CBDescriptor`](cbdescriptor.md) — An object that provides further information about a remote peripheral’s characteristic.
