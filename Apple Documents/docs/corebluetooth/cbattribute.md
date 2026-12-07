---
title: "CBAttribute"
path: /documentation/corebluetooth/cbattribute
url: https://developer.apple.com/documentation/corebluetooth/cbattribute
kind: class
module: Core Bluetooth
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CBAttribute

*Class*

A representation of common aspects of services offered by a peripheral.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class CBAttribute
```

## Overview

Concrete subclasses of [`CBAttribute`](cbattribute.md) (and their mutable counterparts) represent the services a peripheral offers, the characteristics of those services, and the descriptors attached to those characteristics. The concrete subclasses are:

- [`CBService`](cbservice.md)
- [`CBCharacteristic`](cbcharacteristic.md)
- [`CBDescriptor`](cbdescriptor.md)

## Topics

### Identifying an Attribute

- [`uuid`](cbattribute/uuid.md) — The Bluetooth-specific UUID of the attribute.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Inherited By

- [`CBCharacteristic`](cbcharacteristic.md) — A characteristic of a remote peripheral’s service.
- [`CBDescriptor`](cbdescriptor.md) — An object that provides further information about a remote peripheral’s characteristic.
- [`CBService`](cbservice.md) — A collection of data and associated behaviors that accomplish a function or feature of a device.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Peripherals

- [`CBPeripheral`](cbperipheral.md) — A remote peripheral device.
- [`CBPeripheralDelegate`](cbperipheraldelegate.md) — A protocol that provides updates on the use of a peripheral’s services.
- [`CBPeripheralManager`](cbperipheralmanager.md) — An object that manages and advertises peripheral services exposed by this app.
- [`CBPeripheralManagerDelegate`](cbperipheralmanagerdelegate.md) — A protocol that provides updates for local peripheral state and interactions with remote central devices.
- [`CBAttributePermissions`](cbattributepermissions.md) — Values that represent the read, write, and encryption permissions for a characteristic’s value.
