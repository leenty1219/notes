---
title: "CBMutableService"
path: /documentation/corebluetooth/cbmutableservice
url: https://developer.apple.com/documentation/corebluetooth/cbmutableservice
kind: class
module: Core Bluetooth
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CBMutableService

*Class*

A service with writeable property values.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class CBMutableService
```

## Overview

The [`CBMutableService`](cbmutableservice.md) class adds write access to all of the properties in the [`CBService`](cbservice.md) class it inherits from. You use this class to create a service or an included service on a local peripheral device (represented by a [`CBPeripheralManager`](cbperipheralmanager.md) object). After creating a service, you can add it to the peripheral’s local database using the [`add(_:)`](cbperipheralmanager/add(__)~29d7c7.md) method of the [`CBPeripheralManager`](cbperipheralmanager.md) class. After you add a service to the peripheral’s local database, Core Bluetooth caches the service and you can no longer make changes to it.

## Topics

### Creating a Mutable Service

- [`init(type:primary:)`](cbmutableservice/init(type_primary_)~533e9d.md) — Creates a newly initialized mutable service specified by UUID and service type.

### Managing a Mutable Service

- [`characteristics`](cbmutableservice/characteristics.md) — A list of characteristics of a service.
- [`includedServices`](cbmutableservice/includedservices.md) — A list of included services.

## Relationships

### Inherits From

- [`CBService`](cbservice.md) — A collection of data and associated behaviors that accomplish a function or feature of a device.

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
- [`CBCharacteristic`](cbcharacteristic.md) — A characteristic of a remote peripheral’s service.
- [`CBMutableCharacteristic`](cbmutablecharacteristic.md) — A characteristic of a local peripheral’s service.
- [`CBDescriptor`](cbdescriptor.md) — An object that provides further information about a remote peripheral’s characteristic.
- [`CBMutableDescriptor`](cbmutabledescriptor.md) — An object that provides additional information about a local peripheral’s characteristic.
