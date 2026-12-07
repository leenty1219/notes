---
title: "CBDescriptor"
path: /documentation/corebluetooth/cbdescriptor
url: https://developer.apple.com/documentation/corebluetooth/cbdescriptor
kind: class
module: Core Bluetooth
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CBDescriptor

*Class*

An object that provides further information about a remote peripheral’s characteristic.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class CBDescriptor
```

## Overview

[`CBDescriptor`](cbdescriptor.md) and its subclass [`CBMutableDescriptor`](cbmutabledescriptor.md) represent a descriptor of a peripheral’s characteristic. In partcular, [`CBDescriptor`](cbdescriptor.md) objects represent the descriptors of a remote peripheral’s characteristic. Descriptors provide further information about a characteristic’s value. For example, they may describe the value in human-readable form and describe how to format the value for presentation purposes. Characteristic descriptors also indicate whether a characteristic’s value indicates or notifies a client (a central) when the value of the characteristic changes.

[`CBUUID`](cbuuid.md) details six predefined descriptors and their corresponding value types. [`CBDescriptor`](cbdescriptor.md) lists the predefined descriptors and the [`CBUUID`](cbuuid.md) constants that represent them.

| Descriptor type | Descriptor constant |
|---|---|
| Characteristic extended properties | [`CBUUIDCharacteristicExtendedPropertiesString`](cbuuidcharacteristicextendedpropertiesstring.md) |
| Characteristic user description | [`CBUUIDCharacteristicUserDescriptionString`](cbuuidcharacteristicuserdescriptionstring.md) |
| Client characteristic configuration | [`CBUUIDClientCharacteristicConfigurationString`](cbuuidclientcharacteristicconfigurationstring.md) |
| Server characteristic configuration | [`CBUUIDServerCharacteristicConfigurationString`](cbuuidservercharacteristicconfigurationstring.md) |
| Characteristic format | [`CBUUIDCharacteristicFormatString`](cbuuidcharacteristicformatstring.md) |
| Characteristic aggregate format | [`CBUUIDCharacteristicAggregateFormatString`](cbuuidcharacteristicaggregateformatstring.md) |

## Topics

### Identifying a Descriptor

- [`characteristic`](cbdescriptor/characteristic.md) — The characteristic to which this descriptor belongs.

### Accessing Descriptor Data

- [`value`](cbdescriptor/value.md) — The value of the descriptor.

## Relationships

### Inherits From

- [`CBAttribute`](cbattribute.md) — A representation of common aspects of services offered by a peripheral.

### Inherited By

- [`CBMutableDescriptor`](cbmutabledescriptor.md) — An object that provides additional information about a local peripheral’s characteristic.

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
- [`CBMutableDescriptor`](cbmutabledescriptor.md) — An object that provides additional information about a local peripheral’s characteristic.
