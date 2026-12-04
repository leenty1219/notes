---
title: "CBPeer"
path: /documentation/corebluetooth/cbpeer
url: https://developer.apple.com/documentation/corebluetooth/cbpeer
kind: class
module: Core Bluetooth
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CBPeer

*Class*

An object that represents a remote device.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class CBPeer
```

## Overview

The [`CBPeer`](cbpeer.md) class is an abstract base class that defines common behavior for objects representing remote devices. You typically don’t create instances of either [`CBPeer`](cbpeer.md) or its concrete subclasses. Instead, the system creates them for you during the process of peer discovery.

Your app takes the role of either a central (by creating an instance of [`CBCentralManager`](cbcentralmanager.md)) or a peripheral (by creating an instance of [`CBPeripheralManager`](cbperipheralmanager.md)), and interacts through the manager with remote devices in the opposite role. During the process of peer discovery, where a central device scans for peripherals advertising services, the system creates objects from the concrete subclasses of [`CBPeer`](cbpeer.md) to represent discovered remote devices. The concrete subclasses of [`CBPeer`](cbpeer.md) are [`CBPeripheral`](cbperipheral.md) and [`CBCentral`](cbcentral.md).

## Topics

### Identifying a Peer

- [`identifier`](cbpeer/identifier.md) — The UUID associated with the peer.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Inherited By

- [`CBCentral`](cbcentral.md) — A remote device connected to a local app, which is acting as a peripheral.
- [`CBPeripheral`](cbperipheral.md) — A remote peripheral device.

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
- [`CBUUID`](cbuuid.md) — A universally unique identifier, as defined by Bluetooth standards.
