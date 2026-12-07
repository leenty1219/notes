---
title: "CBCharacteristic"
path: /documentation/corebluetooth/cbcharacteristic
url: https://developer.apple.com/documentation/corebluetooth/cbcharacteristic
kind: class
module: Core Bluetooth
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CBCharacteristic

*Class*

A characteristic of a remote peripheral’s service.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class CBCharacteristic
```

## Overview

[`CBCharacteristic`](cbcharacteristic.md) and its subclass [`CBMutableCharacteristic`](cbmutablecharacteristic.md) represent further information about a peripheral’s service. In particular, [`CBCharacteristic`](cbcharacteristic.md) objects represent the characteristics of a remote peripheral’s service. A characteristic contains a single value and any number of descriptors describing that value. The properties of a characteristic determine how you can use a characteristic’s value, and how you access the descriptors.

## Topics

### Identifying a Characteristic

- [`service`](cbcharacteristic/service.md) — The service to which this characteristic belongs.

### Accessing Characteristic Data

- [`value`](cbcharacteristic/value.md) — The value of the characteristic.
- [`descriptors`](cbcharacteristic/descriptors.md) — A list of the descriptors discovered in this characteristic.
- [`properties`](cbcharacteristic/properties.md) — The properties of the characteristic.
- [`CBCharacteristicProperties`](cbcharacteristicproperties.md) — Values that represent the possible properties of a characteristic.
- [`isNotifying`](cbcharacteristic/isnotifying.md) — A Boolean value that indicates whether the characteristic is currently notifying a subscribed central of its value.
- [`isBroadcasted`](cbcharacteristic/isbroadcasted.md) — A Boolean value that indicates whether the characteristic the service broadcasts this characteristic.

## Relationships

### Inherits From

- [`CBAttribute`](cbattribute.md) — A representation of common aspects of services offered by a peripheral.

### Inherited By

- [`CBMutableCharacteristic`](cbmutablecharacteristic.md) — A characteristic of a local peripheral’s service.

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
- [`CBMutableCharacteristic`](cbmutablecharacteristic.md) — A characteristic of a local peripheral’s service.
- [`CBDescriptor`](cbdescriptor.md) — An object that provides further information about a remote peripheral’s characteristic.
- [`CBMutableDescriptor`](cbmutabledescriptor.md) — An object that provides additional information about a local peripheral’s characteristic.
