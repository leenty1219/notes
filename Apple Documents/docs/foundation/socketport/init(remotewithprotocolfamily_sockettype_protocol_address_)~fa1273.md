---
title: "init(remoteWithProtocolFamily:socketType:protocol:address:)"
path: /documentation/foundation/socketport/init(remotewithprotocolfamily:sockettype:protocol:address:)
url: https://developer.apple.com/documentation/foundation/socketport/init(remotewithprotocolfamily:sockettype:protocol:address:)
kind: init
module: Foundation
platforms: "macOS 10.0+"
---

# init(remoteWithProtocolFamily:socketType:protocol:address:)

*Initializer*

Initializes the receiver as a remote socket with the provided arguments.

**Availability:** macOS 10.0+

```swift
init(remoteWithProtocolFamily family: Int32, socketType type: Int32, protocol: Int32, address: Data)
```

## Parameters

- `family`: The protocol family for the socket port. Possible values are defined in `<sys/socket.h>`, such as `AF_LOCAL`, `AF_INET`, and `AF_INET6`.
- `type`: The type of socket.
- `protocol`: The specific protocol to use from the protocol family.
- `address`: The family-specific socket address for the receiver copied into an `NSData` object.

## Discussion

A connection is not opened to the remote address until data is sent.

## See Also

### Creating Instances

- [`init()`](init().md) — Initializes the receiver as a local TCP/IP socket of type `SOCK_STREAM`.
- [`init(tcpPort:)`](init(tcpport_)-6hgbo~c7e3e8.md) — Initializes the receiver as a local TCP/IP socket of type `SOCK_STREAM`, listening on a specified port number.
- [`init(protocolFamily:socketType:protocol:address:)`](init(protocolfamily_sockettype_protocol_address_)~b9e3a7.md) — Initializes the receiver as a local socket with the provided arguments.
- [`init(protocolFamily:socketType:protocol:socket:)`](init(protocolfamily_sockettype_protocol_socket_)~2b9eef.md) — Initializes the receiver with a previously created local socket.
- [`init(remoteWithTCPPort:host:)`](init(remotewithtcpport_host_)~8013dd.md) — Initializes the receiver as a TCP/IP socket of type `SOCK_STREAM` that can connect to a remote host on a specified port.
