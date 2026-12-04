---
title: "CBATTRequest"
path: /documentation/corebluetooth/cbattrequest
url: https://developer.apple.com/documentation/corebluetooth/cbattrequest
kind: class
module: Core Bluetooth
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CBATTRequest

*Class*

A request that uses the Attribute Protocol (ATT).

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class CBATTRequest
```

## Overview

The [`CBATTRequest`](cbattrequest.md) class represents Attribute Protocol (ATT) read and write requests from remote central devices (represented by [`CBCentral`](cbcentral.md) objects). Remote centrals use these ATT requests to read and write characteristic values on local peripherals (represented by [`CBPeripheralManager`](cbperipheralmanager.md) objects). Local peripherals, on the other hand, use the properties of [`CBATTRequest`](cbattrequest.md) objects to respond to the read and write requests appropriately, using the [`respond(to:withResult:)`](cbperipheralmanager/respond(to_withresult_)~58e103.md) method of the [`CBPeripheralManager`](cbperipheralmanager.md) class.

## Topics

### Requesting to Read and Write Characteristic Values

- [`central`](cbattrequest/central.md) — The remote central device that originated the request.
- [`characteristic`](cbattrequest/characteristic.md) — The characteristic to read or write the value of.
- [`value`](cbattrequest/value.md) — The data that the central reads from or writes to the peripheral.
- [`offset`](cbattrequest/offset.md) — The zero-based index of the first byte for the read or write request.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Supporting Types

- [`CBManager`](cbmanager.md) — The abstract base class that manages central and peripheral objects.
- [`CBPeer`](cbpeer.md) — An object that represents a remote device.
- [`CBUUID`](cbuuid.md) — A universally unique identifier, as defined by Bluetooth standards.
