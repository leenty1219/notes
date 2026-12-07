---
title: "CBUUID"
path: /documentation/corebluetooth/cbuuid
url: https://developer.apple.com/documentation/corebluetooth/cbuuid
kind: class
module: Core Bluetooth
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CBUUID

*Class*

A universally unique identifier, as defined by Bluetooth standards.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class CBUUID
```

## Overview

Instances of the [`CBUUID`](cbuuid.md) class represent the 128-bit universally unique identifiers (UUIDs) of attributes used in Bluetooth low energy communication, such as a peripheral’s services, characteristics, and descriptors. This class provides a number of factory methods for dealing with long UUIDs when developing your app. For example, instead of passing around the string representation of a 128-bit Bluetooth low energy attribute in your code, you can create a [`CBUUID`](cbuuid.md) object that represents it, and pass that around instead.

The Bluetooth Special Interest Group (SIG) publishes a list of commonly-used UUIDs, many of which are 16- or 32-bits for convenience. The [`CBUUID`](cbuuid.md) class provides methods that automatically transform these predefined shorter UUIDs into their 128-bit equivalent UUIDs. When you create a [`CBUUID`](cbuuid.md) object from a predefined 16- or 32-bit UUID, Core Bluetooth pre-fills the rest of the 128-bit UUID with the Bluetooth base UUID, as defined in the Bluetooth 4.0 specification, Volume 3, Part F, Section 3.2.1.

In addition to providing methods for creating [`CBUUID`](cbuuid.md) objects, this class defines constants that represent the UUIDs of the Bluetooth-defined characteristic descriptors, as defined in the Bluetooth 4.0 specification, Volume 3, Part G, Section 3.3.3.

## Topics

### Creating New CBUUID Objects

- [`init(string:)`](cbuuid/init(string_)~61b880.md) — Creates a Core Bluetooth UUID object from a 16-, 32-, or 128-bit UUID string.
- [`init(data:)`](cbuuid/init(data_)~bd64cf.md) — Creates a Core Bluetooth UUID object from a 16-, 32-, or 128-bit UUID data container.
- [`init(cfuuid:)`](cbuuid/init(cfuuid_)-3h0ry~c29eda.md) — Creates a Core Bluetooth UUID object from a Core Foundation UUID object. *(deprecated)*
- [`init(nsuuid:)`](cbuuid/init(nsuuid_)-2amob~4ab808.md) — Creates a Core Bluetooth UUID object from a Foundation UUID object.

### Inspecting CBUUID Properties

- [`data`](cbuuid/data.md) — The data of the UUID.
- [`uuidString`](cbuuid/uuidstring.md) — The UUID represented as a string.

### UUID Constants

- [Characteristic Descriptors](characteristic-descriptors.md) — Values that represent the UUIDs of the characteristic descriptors.

### Initializers

- [`init(CFUUID:)`](cbuuid/init(cfuuid_)-9ehvy~cc4085.md) *(deprecated)*
- [`init(NSUUID:)`](cbuuid/init(nsuuid_)-hoyn~43f179.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Supporting Types

- [`CBManager`](cbmanager.md) — The abstract base class that manages central and peripheral objects.
- [`CBATTRequest`](cbattrequest.md) — A request that uses the Attribute Protocol (ATT).
- [`CBPeer`](cbpeer.md) — An object that represents a remote device.
