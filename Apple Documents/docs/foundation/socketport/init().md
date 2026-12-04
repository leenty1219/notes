---
title: "init()"
path: /documentation/foundation/socketport/init()
url: https://developer.apple.com/documentation/foundation/socketport/init()
kind: init
module: Foundation
platforms: "macOS 10.0+"
---

# init()

*Initializer*

Initializes the receiver as a local TCP/IP socket of type `SOCK_STREAM`.

**Availability:** macOS 10.0+

```swift
convenience init()
```

## Return Value

An initialized local TCP/IP socket port of type `SOCK_STREAM`.

## Discussion

The port number is selected by the system.

## See Also

### Related Documentation

- [Distributed Objects Programming Topics](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/DistrObjects/DistrObjects.html#//apple_ref/doc/uid/10000102i)

### Creating Instances

- [`init(tcpPort:)`](init(tcpport_)-6hgbo~c7e3e8.md) — Initializes the receiver as a local TCP/IP socket of type `SOCK_STREAM`, listening on a specified port number.
- [`init(protocolFamily:socketType:protocol:address:)`](init(protocolfamily_sockettype_protocol_address_)~b9e3a7.md) — Initializes the receiver as a local socket with the provided arguments.
- [`init(protocolFamily:socketType:protocol:socket:)`](init(protocolfamily_sockettype_protocol_socket_)~2b9eef.md) — Initializes the receiver with a previously created local socket.
- [`init(remoteWithTCPPort:host:)`](init(remotewithtcpport_host_)~8013dd.md) — Initializes the receiver as a TCP/IP socket of type `SOCK_STREAM` that can connect to a remote host on a specified port.
- [`init(remoteWithProtocolFamily:socketType:protocol:address:)`](init(remotewithprotocolfamily_sockettype_protocol_address_)~fa1273.md) — Initializes the receiver as a remote socket with the provided arguments.
