---
title: "init(protocolFamily:socketType:protocol:socket:)"
path: /documentation/foundation/socketport/init(protocolfamily:sockettype:protocol:socket:)
url: https://developer.apple.com/documentation/foundation/socketport/init(protocolfamily:sockettype:protocol:socket:)
kind: init
module: Foundation
platforms: "macOS 10.0+"
---

# init(protocolFamily:socketType:protocol:socket:)

*Initializer*

Initializes the receiver with a previously created local socket.

**Availability:** macOS 10.0+

```swift
init?(protocolFamily family: Int32, socketType type: Int32, protocol: Int32, socket sock: SocketNativeHandle)
```

## Parameters

- `family`: The protocol family for the provided socket. Possible values are defined in `<sys/socket.h>`, such as `AF_LOCAL`, `AF_INET`, and `AF_INET6`.
- `type`: The type of the provided socket.
- `protocol`: The specific protocol the provided socket uses.
- `sock`: The previously created socket.

## Return Value

A local socket port initialized with the provided socket.

## See Also

### Creating Instances

- [`init()`](init().md) — Initializes the receiver as a local TCP/IP socket of type `SOCK_STREAM`.
- [`init(tcpPort:)`](init(tcpport_)-6hgbo~c7e3e8.md) — Initializes the receiver as a local TCP/IP socket of type `SOCK_STREAM`, listening on a specified port number.
- [`init(protocolFamily:socketType:protocol:address:)`](init(protocolfamily_sockettype_protocol_address_)~b9e3a7.md) — Initializes the receiver as a local socket with the provided arguments.
- [`init(remoteWithTCPPort:host:)`](init(remotewithtcpport_host_)~8013dd.md) — Initializes the receiver as a TCP/IP socket of type `SOCK_STREAM` that can connect to a remote host on a specified port.
- [`init(remoteWithProtocolFamily:socketType:protocol:address:)`](init(remotewithprotocolfamily_sockettype_protocol_address_)~fa1273.md) — Initializes the receiver as a remote socket with the provided arguments.
