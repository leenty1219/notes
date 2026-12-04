---
title: "CBL2CAPChannel"
path: /documentation/corebluetooth/cbl2capchannel
url: https://developer.apple.com/documentation/corebluetooth/cbl2capchannel
kind: class
module: Core Bluetooth
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+"
---

# CBL2CAPChannel

*Class*

A live L2CAP connection to a remote device.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+

```swift
class CBL2CAPChannel
```

## Topics

### Accessing Streams

- [`inputStream`](cbl2capchannel/inputstream.md) — The stream used for reading data from the remote peer.
- [`outputStream`](cbl2capchannel/outputstream.md) — The stream used for writing data to the peer.

### Accessing the Peer

- [`peer`](cbl2capchannel/peer.md) — The peer connected to the channel.

### Accessing the Protocol/Service Multiplexer

- [`psm`](cbl2capchannel/psm.md) — The PSM of the channel.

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

### Working with L2CAP Channels

- [`openL2CAPChannel(_:)`](cbperipheral/openl2capchannel(__)~23f523.md) — Attempts to open an L2CAP channel to the peripheral using the supplied Protocol/Service Multiplexer (PSM).
- [`CBL2CAPPSM`](cbl2cappsm.md) — The type of PSM identifiers.
