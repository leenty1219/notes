---
title: "CBManager"
path: /documentation/corebluetooth/cbmanager
url: https://developer.apple.com/documentation/corebluetooth/cbmanager
kind: class
module: Core Bluetooth
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# CBManager

*Class*

The abstract base class that manages central and peripheral objects.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
class CBManager
```

## Topics

### Accessing the Manager’s Properties

- [`state`](cbmanager/state.md) — The current state of the manager.
- [`CBManagerState`](cbmanagerstate.md) — The possible states of a Core Bluetooth manager.

### Determining Authorization State

- [`authorization`](cbmanager/authorization-swift.type.property.md) — The current authorization status for using Bluetooth.
- [`CBManagerAuthorization`](cbmanagerauthorization.md) — The current authorization state of a Core Bluetooth manager.

### Deprecated Properties

- [`authorization`](cbmanager/authorization-swift.property.md) — The current authorization status for using Bluetooth. *(deprecated)*

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Inherited By

- [`CBCentralManager`](cbcentralmanager.md) — An object that scans for, discovers, connects to, and manages peripherals.
- [`CBPeripheralManager`](cbperipheralmanager.md) — An object that manages and advertises peripheral services exposed by this app.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Supporting Types

- [`CBATTRequest`](cbattrequest.md) — A request that uses the Attribute Protocol (ATT).
- [`CBPeer`](cbpeer.md) — An object that represents a remote device.
- [`CBUUID`](cbuuid.md) — A universally unique identifier, as defined by Bluetooth standards.
