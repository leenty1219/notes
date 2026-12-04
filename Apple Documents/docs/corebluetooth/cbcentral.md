---
title: "CBCentral"
path: /documentation/corebluetooth/cbcentral
url: https://developer.apple.com/documentation/corebluetooth/cbcentral
kind: class
module: Core Bluetooth
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CBCentral

*Class*

A remote device connected to a local app, which is acting as a peripheral.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class CBCentral
```

## Overview

The [`CBCentral`](cbcentral.md) class represents remote central devices (or *centrals*) that have connected to an app implementing the peripheral role on a local device. Remote centrals use universally unique identifiers (UUIDs), represented by [`NSUUID`](../foundation/nsuuid.md) objects, to identify themselves.

## Topics

### Identifying a Remote Central

- [`maximumUpdateValueLength`](cbcentral/maximumupdatevaluelength.md) — The maximum amount of data, in bytes, that the central can receive in a single notification or indication.

## Relationships

### Inherits From

- [`CBPeer`](cbpeer.md) — An object that represents a remote device.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Centrals

- [`CBCentralManager`](cbcentralmanager.md) — An object that scans for, discovers, connects to, and manages peripherals.
- [`CBCentralManagerDelegate`](cbcentralmanagerdelegate.md) — A protocol that provides updates for the discovery and management of peripheral devices.
