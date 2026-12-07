---
title: "SocketPort"
path: /documentation/foundation/socketport
url: https://developer.apple.com/documentation/foundation/socketport
kind: class
module: Foundation
platforms: "macOS 10.0+"
---

# SocketPort

*Class*

A port that represents a BSD socket.

**Availability:** macOS 10.0+

```swift
class SocketPort
```

## Overview

A [`SocketPort`](socketport.md) object can be used as an endpoint for distributed object connections. Companion classes, [`NSMachPort`](nsmachport.md) and [`MessagePort`](messageport.md), allow for local (on the same machine) communication only. The [`SocketPort`](socketport.md) class allows for both local and remote communication, but may be more expensive than the others for the local case.

> **Note**
>
>  The [`SocketPort`](socketport.md) class conforms to the [`NSCoding`](nscoding.md) protocol, but only supports coding by an [`NSPortCoder`](nsportcoder.md). [`Port`](port.md) and its other subclasses do not support archiving.

## Topics

### Creating Instances

- [`init()`](socketport/init().md) — Initializes the receiver as a local TCP/IP socket of type `SOCK_STREAM`.
- [`init(tcpPort:)`](socketport/init(tcpport_)-6hgbo~c7e3e8.md) — Initializes the receiver as a local TCP/IP socket of type `SOCK_STREAM`, listening on a specified port number.
- [`init(protocolFamily:socketType:protocol:address:)`](socketport/init(protocolfamily_sockettype_protocol_address_)~b9e3a7.md) — Initializes the receiver as a local socket with the provided arguments.
- [`init(protocolFamily:socketType:protocol:socket:)`](socketport/init(protocolfamily_sockettype_protocol_socket_)~2b9eef.md) — Initializes the receiver with a previously created local socket.
- [`init(remoteWithTCPPort:host:)`](socketport/init(remotewithtcpport_host_)~8013dd.md) — Initializes the receiver as a TCP/IP socket of type `SOCK_STREAM` that can connect to a remote host on a specified port.
- [`init(remoteWithProtocolFamily:socketType:protocol:address:)`](socketport/init(remotewithprotocolfamily_sockettype_protocol_address_)~fa1273.md) — Initializes the receiver as a remote socket with the provided arguments.

### Getting Information

- [`address`](socketport/address.md) — The receiver’s socket address structure stored inside an [`NSData`](nsdata.md) object.
- [`protocol`](socketport/protocol.md) — The protocol that the receiver uses for communication.
- [`protocolFamily`](socketport/protocolfamily.md) — The protocol family that the receiver uses for communication.
- [`socket`](socketport/socket.md) — The receiver’s native socket identifier on the platform.
- [`socketType`](socketport/sockettype.md) — The receiver’s socket type.

### Initializers

- [`init(TCPPort:)`](socketport/init(tcpport_)-17uiq~1a679a.md)

## Relationships

### Inherits From

- [`Port`](port.md) — An abstract class that represents a communication channel.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Sockets

- [`Host`](host.md) — A representation of an individual host on the network. *(deprecated)*
- [`Port`](port.md) — An abstract class that represents a communication channel.
