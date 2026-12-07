---
title: "CBService"
path: /documentation/corebluetooth/cbservice
url: https://developer.apple.com/documentation/corebluetooth/cbservice
kind: class
module: Core Bluetooth
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CBService

*Class*

A collection of data and associated behaviors that accomplish a function or feature of a device.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class CBService
```

## Overview

[`CBService`](cbservice.md) objects represent services of a remote peripheral. Services are either primary or secondary and may contain multiple characteristics or included services (references to other services).

## Topics

### Identifying a Service

- [`peripheral`](cbservice/peripheral.md) — The peripheral to which this service belongs.
- [`isPrimary`](cbservice/isprimary.md) — A Boolean value that indicates whether the type of service is primary or secondary.

### Accessing Service Data

- [`characteristics`](cbservice/characteristics.md) — A list of characteristics discovered in this service.
- [`includedServices`](cbservice/includedservices.md) — A list of included services discovered in this service.

## Relationships

### Inherits From

- [`CBAttribute`](cbattribute.md) — A representation of common aspects of services offered by a peripheral.

### Inherited By

- [`CBMutableService`](cbmutableservice.md) — A service with writeable property values.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Services

- [`CBMutableService`](cbmutableservice.md) — A service with writeable property values.
- [`CBCharacteristic`](cbcharacteristic.md) — A characteristic of a remote peripheral’s service.
- [`CBMutableCharacteristic`](cbmutablecharacteristic.md) — A characteristic of a local peripheral’s service.
- [`CBDescriptor`](cbdescriptor.md) — An object that provides further information about a remote peripheral’s characteristic.
- [`CBMutableDescriptor`](cbmutabledescriptor.md) — An object that provides additional information about a local peripheral’s characteristic.
